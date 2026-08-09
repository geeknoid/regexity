//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_class_unicode_000";
regexity::regex!(Native0, "([^\\\\] )", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([^\\\\] )", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(['‘’‚‛])", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(['‘’‚‛])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(k|q)_proj.weight", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(k|q)_proj.weight", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\d)(\\,)(\\d)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\d)(\\,)(\\d)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\d([A-Z])", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\d([A-Z])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, ".. note::", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, ".. note::", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, ".. seealso::", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, ".. seealso::", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "'(....-....-....-....)';", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "'(....-....-....-....)';", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "The answer is ([A-Z]).", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "The answer is ([A-Z]).", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\\\([{}()+-.*?^$\\[\\]\\s\\\\|])",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\\\([{}()+-.*?^$\\[\\]\\s\\\\|])", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "seed=(\\d)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "seed=(\\d)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "split_idx=(\\d)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "split_idx=(\\d)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "HTTP/(\\d)\\.(\\d)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "HTTP/(\\d)\\.(\\d)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "@[\\^~!=<>\\d]", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "@[\\^~!=<>\\d]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "self_attn.proj", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "self_attn.proj", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "encoder.norm", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "encoder.norm", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "decoder.logits_dense", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "decoder.logits_dense", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "encoder.cls_token", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "encoder.cls_token", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "encoder.pos_embed", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "encoder.pos_embed", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "a.a", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "a.a", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "encoder.patch_embed.proj", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "encoder.patch_embed.proj", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^a-zA-Z0-9.\\-_]", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^a-zA-Z0-9.\\-_]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^0-9A-Za-z_\\-\\.\\ :/]", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^0-9A-Za-z_\\-\\.\\ :/]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "[^\t\n\r -~\u{80}-\u{d7ff}\u{e000}-�𐀀-\u{10ffff}]",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "[^\t\n\r -~\u{80}-\u{d7ff}\u{e000}-�𐀀-\u{10ffff}]",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[.。．｡]", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[.。．｡]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[\\x00-\\x1f\\x7f-\\x9f]", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[\\x00-\\x1f\\x7f-\\x9f]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[^a-zA-Z0-9_]", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[^a-zA-Z0-9_]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^A-Za-z0-9_.-]", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^A-Za-z0-9_.-]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^-!#$%&'*+.^_`|~0-9a-zA-Z]", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^-!#$%&'*+.^_`|~0-9a-zA-Z]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[\\s,/+\\[\\]()]", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[\\s,/+\\[\\]()]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[\\u3400-\\u9fff]", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[\\u3400-\\u9fff]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^ -~]|[&\"]", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^ -~]|[&\"]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2513usize,
        id: "7bde1dd4db370756",
        pattern: "([^\\\\] )",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2106",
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
        index: 2287usize,
        id: "6c370145c2375faf",
        pattern: "(['‘’‚‛])",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_powershell/_script.py#L13",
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
        index: 3116usize,
        id: "0497db7488175bea",
        pattern: "(k|q)_proj.weight",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/csm/convert_csm.py#L176",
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
        index: 14918usize,
        id: "a653d808677b5272",
        pattern: "(\\d)(\\,)(\\d)",
        engine: "Python re",
        url: "https://github.com/cvlab-columbia/viper/blob/09fe3465224766860d8dd4ec48db942f22b05092/datasets/gqa.py#L124",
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
        index: 8009usize,
        id: "e0688eb7b99be28e",
        pattern: "\\d([A-Z])",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/template/defaultfilters.py#L302",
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
        index: 3551usize,
        id: "af470f8b02c71bc7",
        pattern: ".. note::",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L477",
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
        index: 3552usize,
        id: "ee7e53a9b6ecc969",
        pattern: ".. seealso::",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L478",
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
        index: 14906usize,
        id: "b51ccf86ead0528c",
        pattern: "'(....-....-....-....)';",
        engine: "Python re",
        url: "https://github.com/DenisCarriere/geocoder/blob/39b9999ec70e61da9fa52fe9fe82a261ad70fa8b/geocoder/keys.py#L32",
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
        index: 15083usize,
        id: "c622f46d5732e53f",
        pattern: "The answer is ([A-Z]).",
        engine: "Python re",
        url: "https://github.com/WildVision-AI/WildVision-Arena/blob/364d739c1f4fcf369db8363f17dc49e38dfb7ac4/arena/vlm_utils/llava/eval/eval_science_qa.py#L70",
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
        index: 7491usize,
        id: "70ec28587cc56a8d",
        pattern: "\\\\([{}()+-.*?^$\\[\\]\\s\\\\|])",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/raises.py#L355",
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
        index: 14982usize,
        id: "a2932c322a8a68a0",
        pattern: "seed=(\\d)",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L18",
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
        index: 14981usize,
        id: "fb969da342f72175",
        pattern: "split_idx=(\\d)",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L17",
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
        index: 4875usize,
        id: "839aec7defa8b150",
        pattern: "HTTP/(\\d)\\.(\\d)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/http_parser.py#L90",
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
        index: 4547usize,
        id: "e48b2df87142ad9f",
        pattern: "@[\\^~!=<>\\d]",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/dependency_specification.py#L99",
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
        index: 13732usize,
        id: "4dfe7820f9d0b920",
        pattern: "self_attn.proj",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/blip/convert_blip_original_pytorch_to_hf.py#L77",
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
        index: 13233usize,
        id: "590585be34ba9889",
        pattern: "encoder.norm",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/blip/convert_blip_original_pytorch_to_hf.py#L67",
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
        index: 13197usize,
        id: "6c4298b760fc8923",
        pattern: "decoder.logits_dense",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/dia/convert_dia_to_hf.py#L129",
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
        index: 13232usize,
        id: "8e641b4e23ece0fb",
        pattern: "encoder.cls_token",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/blip/convert_blip_original_pytorch_to_hf.py#L74",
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
        index: 13235usize,
        id: "9b13e3d39d7c2519",
        pattern: "encoder.pos_embed",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/blip/convert_blip_original_pytorch_to_hf.py#L72",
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
        index: 14948usize,
        id: "e61d9c1904665745",
        pattern: "a.a",
        engine: "Python re",
        url: "https://github.com/mathics/Mathics/blob/318e06dea8f1c70758a50cb2f95c9900150e3a68/mathics/core/definitions.py#L24",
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
        index: 13234usize,
        id: "2464e210a2c5902a",
        pattern: "encoder.patch_embed.proj",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/blip/convert_blip_original_pytorch_to_hf.py#L69",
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
        index: 6086usize,
        id: "0029ebc8a6b6f3fb",
        pattern: "[^a-zA-Z0-9.\\-_]",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/fastapi/_compat/v2.py#L426",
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
        index: 5906usize,
        id: "046a5b6fff8546f0",
        pattern: "[^0-9A-Za-z_\\-\\.\\ :/]",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/integrations/integration_utils.py#L1433",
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
        index: 5848usize,
        id: "1b06728b26c23c00",
        pattern: "[^\t\n\r -~\u{80}-\u{d7ff}\u{e000}-�𐀀-\u{10ffff}]",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/junitxml.py#L64",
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
        index: 14988usize,
        id: "1f0a8eb09f486e44",
        pattern: "[.。．｡]",
        engine: "Python re",
        url: "https://github.com/4shadoww/hakkuframework/blob/409a11fc3819d251f86faa3473439f8c19066a21/lib/idna/core.py#L10",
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
        index: 5812usize,
        id: "20b53107c864cdcc",
        pattern: "[\\x00-\\x1f\\x7f-\\x9f]",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/utils/terminal.py#L25",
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
        index: 6101usize,
        id: "23e160b22fe0c792",
        pattern: "[^a-zA-Z0-9_]",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_backends/_meson.py#L15",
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
        index: 5946usize,
        id: "35e476d59a2cfb01",
        pattern: "[^A-Za-z0-9_.-]",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/utils.py#L37",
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
        index: 5867usize,
        id: "3e3aecea9434cad8",
        pattern: "[^-!#$%&'*+.^_`|~0-9a-zA-Z]",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/client_reqrep.py#L83",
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
        index: 5728usize,
        id: "40c6fc5254b2f441",
        pattern: "[\\s,/+\\[\\]()]",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L3006",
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
        index: 15098usize,
        id: "5526a9bdfb1d2770",
        pattern: "[\\u3400-\\u9fff]",
        engine: "Python re",
        url: "https://github.com/peng-yu523/FaultDiff/blob/0267ea23b9b741d7fa152e80ece4881f2894bb55/scripts/check_release.py#L28",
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
        index: 5851usize,
        id: "5bb7012873ccf5f2",
        pattern: "[^ -~]|[&\"]",
        engine: "Python re",
        url: "https://github.com/networkx/networkx/blob/cfc6b79fc53f583aa15a79b2187ae30bd4f480ed/networkx/readwrite/gml.py#L56",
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
    fn setup_native_7bde1dd4db370756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BDE1DD4DB370756,
        GROUP_NAME,
        "count_python_pattern_7bde1dd4db370756"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bde1dd4db370756)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bde1dd4db370756)]
    fn native_7bde1dd4db370756(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bde1dd4db370756"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bde1dd4db370756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BDE1DD4DB370756,
        GROUP_NAME,
        "count_rust_pattern_7bde1dd4db370756"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bde1dd4db370756)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bde1dd4db370756)]
    fn rust_7bde1dd4db370756(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bde1dd4db370756"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bde1dd4db370756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BDE1DD4DB370756,
        GROUP_NAME,
        "count_rust_pattern_7bde1dd4db370756"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bde1dd4db370756)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bde1dd4db370756)]
    fn reference_7bde1dd4db370756(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bde1dd4db370756"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c370145c2375faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C370145C2375FAF,
        GROUP_NAME,
        "count_rust_pattern_6c370145c2375faf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c370145c2375faf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c370145c2375faf)]
    fn rust_6c370145c2375faf(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c370145c2375faf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c370145c2375faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C370145C2375FAF,
        GROUP_NAME,
        "count_rust_pattern_6c370145c2375faf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c370145c2375faf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c370145c2375faf)]
    fn reference_6c370145c2375faf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c370145c2375faf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0497db7488175bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0497DB7488175BEA,
        GROUP_NAME,
        "count_rust_k_q_proj_weight_0497db7488175bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0497db7488175bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0497db7488175bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0497db7488175bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0497db7488175bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0497db7488175bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0497db7488175bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0497db7488175bea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0497db7488175bea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0497db7488175bea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0497db7488175bea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0497db7488175bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0497db7488175bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0497db7488175bea)]
    fn rust_0497db7488175bea(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0497db7488175bea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0497db7488175bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0497DB7488175BEA,
        GROUP_NAME,
        "count_rust_k_q_proj_weight_0497db7488175bea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0497db7488175bea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0497db7488175bea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0497db7488175bea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0497db7488175bea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0497db7488175bea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0497db7488175bea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0497db7488175bea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0497db7488175bea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0497db7488175bea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0497db7488175bea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0497db7488175bea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0497db7488175bea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0497db7488175bea)]
    fn reference_0497db7488175bea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0497db7488175bea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a653d808677b5272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A653D808677B5272, GROUP_NAME, "count_rust_d_d_a653d808677b5272")]
    #[bench::empty(args = (0usize), setup = setup_rust_a653d808677b5272)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a653d808677b5272)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a653d808677b5272)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a653d808677b5272)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a653d808677b5272)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a653d808677b5272)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a653d808677b5272)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a653d808677b5272)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a653d808677b5272)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a653d808677b5272)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a653d808677b5272)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a653d808677b5272)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a653d808677b5272)]
    fn rust_a653d808677b5272(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a653d808677b5272"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a653d808677b5272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A653D808677B5272,
        GROUP_NAME,
        "count_rust_d_d_a653d808677b5272"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a653d808677b5272)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a653d808677b5272)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a653d808677b5272)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a653d808677b5272)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a653d808677b5272)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a653d808677b5272)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a653d808677b5272)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a653d808677b5272)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a653d808677b5272)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a653d808677b5272)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a653d808677b5272)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a653d808677b5272)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a653d808677b5272)]
    fn reference_a653d808677b5272(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a653d808677b5272"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0688eb7b99be28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0688EB7B99BE28E, GROUP_NAME, "count_rust_d_a_z_e0688eb7b99be28e")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0688eb7b99be28e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0688eb7b99be28e)]
    fn rust_e0688eb7b99be28e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0688eb7b99be28e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0688eb7b99be28e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0688EB7B99BE28E,
        GROUP_NAME,
        "count_rust_d_a_z_e0688eb7b99be28e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0688eb7b99be28e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0688eb7b99be28e)]
    fn reference_e0688eb7b99be28e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0688eb7b99be28e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af470f8b02c71bc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AF470F8B02C71BC7, GROUP_NAME, "count_rust_note_af470f8b02c71bc7")]
    #[bench::empty(args = (0usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af470f8b02c71bc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af470f8b02c71bc7)]
    fn rust_af470f8b02c71bc7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af470f8b02c71bc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af470f8b02c71bc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF470F8B02C71BC7,
        GROUP_NAME,
        "count_rust_note_af470f8b02c71bc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af470f8b02c71bc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af470f8b02c71bc7)]
    fn reference_af470f8b02c71bc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af470f8b02c71bc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee7e53a9b6ecc969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE7E53A9B6ECC969,
        GROUP_NAME,
        "count_rust_seealso_ee7e53a9b6ecc969"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee7e53a9b6ecc969)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee7e53a9b6ecc969)]
    fn rust_ee7e53a9b6ecc969(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee7e53a9b6ecc969"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee7e53a9b6ecc969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE7E53A9B6ECC969,
        GROUP_NAME,
        "count_rust_seealso_ee7e53a9b6ecc969"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee7e53a9b6ecc969)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee7e53a9b6ecc969)]
    fn reference_ee7e53a9b6ecc969(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee7e53a9b6ecc969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b51ccf86ead0528c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B51CCF86EAD0528C,
        GROUP_NAME,
        "count_rust_pattern_b51ccf86ead0528c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b51ccf86ead0528c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b51ccf86ead0528c)]
    fn rust_b51ccf86ead0528c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b51ccf86ead0528c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b51ccf86ead0528c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B51CCF86EAD0528C,
        GROUP_NAME,
        "count_rust_pattern_b51ccf86ead0528c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b51ccf86ead0528c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b51ccf86ead0528c)]
    fn reference_b51ccf86ead0528c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b51ccf86ead0528c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c622f46d5732e53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C622F46D5732E53F,
        GROUP_NAME,
        "count_rust_the_answer_is_a_c622f46d5732e53f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c622f46d5732e53f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c622f46d5732e53f)]
    fn rust_c622f46d5732e53f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c622f46d5732e53f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c622f46d5732e53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C622F46D5732E53F,
        GROUP_NAME,
        "count_rust_the_answer_is_a_c622f46d5732e53f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c622f46d5732e53f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c622f46d5732e53f)]
    fn reference_c622f46d5732e53f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c622f46d5732e53f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70ec28587cc56a8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_70EC28587CC56A8D, GROUP_NAME, "count_python_s_70ec28587cc56a8d")]
    #[bench::empty(args = (0usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70ec28587cc56a8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70ec28587cc56a8d)]
    fn native_70ec28587cc56a8d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70ec28587cc56a8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70ec28587cc56a8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_70EC28587CC56A8D, GROUP_NAME, "count_rust_s_70ec28587cc56a8d")]
    #[bench::empty(args = (0usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70ec28587cc56a8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70ec28587cc56a8d)]
    fn rust_70ec28587cc56a8d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70ec28587cc56a8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70ec28587cc56a8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70EC28587CC56A8D,
        GROUP_NAME,
        "count_rust_s_70ec28587cc56a8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70ec28587cc56a8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70ec28587cc56a8d)]
    fn reference_70ec28587cc56a8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70ec28587cc56a8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2932c322a8a68a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2932C322A8A68A0,
        GROUP_NAME,
        "count_rust_seed_d_a2932c322a8a68a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2932c322a8a68a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2932c322a8a68a0)]
    fn rust_a2932c322a8a68a0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2932c322a8a68a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2932c322a8a68a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2932C322A8A68A0,
        GROUP_NAME,
        "count_rust_seed_d_a2932c322a8a68a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2932c322a8a68a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2932c322a8a68a0)]
    fn reference_a2932c322a8a68a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2932c322a8a68a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb969da342f72175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB969DA342F72175,
        GROUP_NAME,
        "count_rust_split_idx_d_fb969da342f72175"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb969da342f72175)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb969da342f72175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb969da342f72175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb969da342f72175)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb969da342f72175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb969da342f72175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb969da342f72175)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb969da342f72175)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb969da342f72175)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb969da342f72175)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb969da342f72175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb969da342f72175)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb969da342f72175)]
    fn rust_fb969da342f72175(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb969da342f72175"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb969da342f72175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB969DA342F72175,
        GROUP_NAME,
        "count_rust_split_idx_d_fb969da342f72175"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb969da342f72175)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb969da342f72175)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb969da342f72175)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb969da342f72175)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb969da342f72175)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb969da342f72175)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb969da342f72175)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb969da342f72175)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb969da342f72175)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb969da342f72175)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb969da342f72175)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb969da342f72175)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb969da342f72175)]
    fn reference_fb969da342f72175(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb969da342f72175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_839aec7defa8b150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_839AEC7DEFA8B150,
        GROUP_NAME,
        "count_rust_http_d_d_839aec7defa8b150"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::space_run(args = (8usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::alternating(args = (10usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_839aec7defa8b150)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_839aec7defa8b150)]
    fn rust_839aec7defa8b150(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_839aec7defa8b150"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_839aec7defa8b150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_839AEC7DEFA8B150,
        GROUP_NAME,
        "count_rust_http_d_d_839aec7defa8b150"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_839aec7defa8b150)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_839aec7defa8b150)]
    fn reference_839aec7defa8b150(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_839aec7defa8b150"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e48b2df87142ad9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E48B2DF87142AD9F, GROUP_NAME, "count_rust_d_e48b2df87142ad9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e48b2df87142ad9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e48b2df87142ad9f)]
    fn rust_e48b2df87142ad9f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e48b2df87142ad9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e48b2df87142ad9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E48B2DF87142AD9F,
        GROUP_NAME,
        "count_rust_d_e48b2df87142ad9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e48b2df87142ad9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e48b2df87142ad9f)]
    fn reference_e48b2df87142ad9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e48b2df87142ad9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dfe7820f9d0b920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DFE7820F9D0B920,
        GROUP_NAME,
        "count_rust_self_attn_proj_4dfe7820f9d0b920"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dfe7820f9d0b920)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dfe7820f9d0b920)]
    fn rust_4dfe7820f9d0b920(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dfe7820f9d0b920"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dfe7820f9d0b920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DFE7820F9D0B920,
        GROUP_NAME,
        "count_rust_self_attn_proj_4dfe7820f9d0b920"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dfe7820f9d0b920)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dfe7820f9d0b920)]
    fn reference_4dfe7820f9d0b920(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dfe7820f9d0b920"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_590585be34ba9889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_590585BE34BA9889,
        GROUP_NAME,
        "count_rust_encoder_norm_590585be34ba9889"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_590585be34ba9889)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_590585be34ba9889)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_590585be34ba9889)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_590585be34ba9889)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_590585be34ba9889)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_590585be34ba9889)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_590585be34ba9889)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_590585be34ba9889)]
    #[bench::space_run(args = (8usize), setup = setup_rust_590585be34ba9889)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_590585be34ba9889)]
    #[bench::alternating(args = (10usize), setup = setup_rust_590585be34ba9889)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_590585be34ba9889)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_590585be34ba9889)]
    fn rust_590585be34ba9889(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_590585be34ba9889"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_590585be34ba9889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_590585BE34BA9889,
        GROUP_NAME,
        "count_rust_encoder_norm_590585be34ba9889"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_590585be34ba9889)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_590585be34ba9889)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_590585be34ba9889)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_590585be34ba9889)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_590585be34ba9889)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_590585be34ba9889)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_590585be34ba9889)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_590585be34ba9889)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_590585be34ba9889)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_590585be34ba9889)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_590585be34ba9889)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_590585be34ba9889)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_590585be34ba9889)]
    fn reference_590585be34ba9889(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_590585be34ba9889"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c4298b760fc8923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C4298B760FC8923,
        GROUP_NAME,
        "count_rust_decoder_logits_dense_6c4298b760fc8923"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c4298b760fc8923)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c4298b760fc8923)]
    fn rust_6c4298b760fc8923(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c4298b760fc8923"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c4298b760fc8923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C4298B760FC8923,
        GROUP_NAME,
        "count_rust_decoder_logits_dense_6c4298b760fc8923"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c4298b760fc8923)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c4298b760fc8923)]
    fn reference_6c4298b760fc8923(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c4298b760fc8923"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e641b4e23ece0fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E641B4E23ECE0FB,
        GROUP_NAME,
        "count_rust_encoder_cls_token_8e641b4e23ece0fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e641b4e23ece0fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e641b4e23ece0fb)]
    fn rust_8e641b4e23ece0fb(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e641b4e23ece0fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e641b4e23ece0fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E641B4E23ECE0FB,
        GROUP_NAME,
        "count_rust_encoder_cls_token_8e641b4e23ece0fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e641b4e23ece0fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e641b4e23ece0fb)]
    fn reference_8e641b4e23ece0fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e641b4e23ece0fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b13e3d39d7c2519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B13E3D39D7C2519,
        GROUP_NAME,
        "count_rust_encoder_pos_embed_9b13e3d39d7c2519"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b13e3d39d7c2519)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b13e3d39d7c2519)]
    fn rust_9b13e3d39d7c2519(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b13e3d39d7c2519"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b13e3d39d7c2519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B13E3D39D7C2519,
        GROUP_NAME,
        "count_rust_encoder_pos_embed_9b13e3d39d7c2519"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b13e3d39d7c2519)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b13e3d39d7c2519)]
    fn reference_9b13e3d39d7c2519(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b13e3d39d7c2519"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e61d9c1904665745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E61D9C1904665745, GROUP_NAME, "count_rust_a_a_e61d9c1904665745")]
    #[bench::empty(args = (0usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e61d9c1904665745)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e61d9c1904665745)]
    fn rust_e61d9c1904665745(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e61d9c1904665745"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e61d9c1904665745(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E61D9C1904665745,
        GROUP_NAME,
        "count_rust_a_a_e61d9c1904665745"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e61d9c1904665745)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e61d9c1904665745)]
    fn reference_e61d9c1904665745(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e61d9c1904665745"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2464e210a2c5902a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2464E210A2C5902A,
        GROUP_NAME,
        "count_rust_encoder_patch_embed_proj_2464e210a2c5902a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2464e210a2c5902a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2464e210a2c5902a)]
    fn rust_2464e210a2c5902a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2464e210a2c5902a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2464e210a2c5902a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2464E210A2C5902A,
        GROUP_NAME,
        "count_rust_encoder_patch_embed_proj_2464e210a2c5902a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2464e210a2c5902a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2464e210a2c5902a)]
    fn reference_2464e210a2c5902a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2464e210a2c5902a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0029ebc8a6b6f3fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0029EBC8A6B6F3FB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0029ebc8a6b6f3fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0029ebc8a6b6f3fb)]
    fn rust_0029ebc8a6b6f3fb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0029ebc8a6b6f3fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0029ebc8a6b6f3fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0029EBC8A6B6F3FB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0029ebc8a6b6f3fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0029ebc8a6b6f3fb)]
    fn reference_0029ebc8a6b6f3fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0029ebc8a6b6f3fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_046a5b6fff8546f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_046A5B6FFF8546F0,
        GROUP_NAME,
        "count_rust_0_9a_za_z_046a5b6fff8546f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_046a5b6fff8546f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_046a5b6fff8546f0)]
    fn rust_046a5b6fff8546f0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_046a5b6fff8546f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_046a5b6fff8546f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_046A5B6FFF8546F0,
        GROUP_NAME,
        "count_rust_0_9a_za_z_046a5b6fff8546f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_046a5b6fff8546f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_046a5b6fff8546f0)]
    fn reference_046a5b6fff8546f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_046a5b6fff8546f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b06728b26c23c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B06728B26C23C00,
        GROUP_NAME,
        "count_python_pattern_1b06728b26c23c00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b06728b26c23c00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b06728b26c23c00)]
    fn native_1b06728b26c23c00(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b06728b26c23c00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b06728b26c23c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B06728B26C23C00,
        GROUP_NAME,
        "count_rust_pattern_1b06728b26c23c00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b06728b26c23c00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b06728b26c23c00)]
    fn rust_1b06728b26c23c00(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b06728b26c23c00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b06728b26c23c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B06728B26C23C00,
        GROUP_NAME,
        "count_rust_pattern_1b06728b26c23c00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b06728b26c23c00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b06728b26c23c00)]
    fn reference_1b06728b26c23c00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b06728b26c23c00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f0a8eb09f486e44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F0A8EB09F486E44,
        GROUP_NAME,
        "count_rust_pattern_1f0a8eb09f486e44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f0a8eb09f486e44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f0a8eb09f486e44)]
    fn rust_1f0a8eb09f486e44(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f0a8eb09f486e44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f0a8eb09f486e44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F0A8EB09F486E44,
        GROUP_NAME,
        "count_rust_pattern_1f0a8eb09f486e44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f0a8eb09f486e44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f0a8eb09f486e44)]
    fn reference_1f0a8eb09f486e44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f0a8eb09f486e44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20b53107c864cdcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20B53107C864CDCC,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_x9f_20b53107c864cdcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20b53107c864cdcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20b53107c864cdcc)]
    fn rust_20b53107c864cdcc(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20b53107c864cdcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20b53107c864cdcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20B53107C864CDCC,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_x9f_20b53107c864cdcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20b53107c864cdcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20b53107c864cdcc)]
    fn reference_20b53107c864cdcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20b53107c864cdcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23e160b22fe0c792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23E160B22FE0C792,
        GROUP_NAME,
        "count_rust_a_za_z0_9_23e160b22fe0c792"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23e160b22fe0c792)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23e160b22fe0c792)]
    fn rust_23e160b22fe0c792(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23e160b22fe0c792"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23e160b22fe0c792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23E160B22FE0C792,
        GROUP_NAME,
        "count_rust_a_za_z0_9_23e160b22fe0c792"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23e160b22fe0c792)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23e160b22fe0c792)]
    fn reference_23e160b22fe0c792(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23e160b22fe0c792"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35e476d59a2cfb01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35E476D59A2CFB01,
        GROUP_NAME,
        "count_rust_a_za_z0_9_35e476d59a2cfb01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35e476d59a2cfb01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35e476d59a2cfb01)]
    fn rust_35e476d59a2cfb01(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35e476d59a2cfb01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35e476d59a2cfb01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35E476D59A2CFB01,
        GROUP_NAME,
        "count_rust_a_za_z0_9_35e476d59a2cfb01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35e476d59a2cfb01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35e476d59a2cfb01)]
    fn reference_35e476d59a2cfb01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35e476d59a2cfb01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e3aecea9434cad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E3AECEA9434CAD8,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3e3aecea9434cad8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e3aecea9434cad8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e3aecea9434cad8)]
    fn rust_3e3aecea9434cad8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e3aecea9434cad8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e3aecea9434cad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E3AECEA9434CAD8,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3e3aecea9434cad8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e3aecea9434cad8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e3aecea9434cad8)]
    fn reference_3e3aecea9434cad8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e3aecea9434cad8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40c6fc5254b2f441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_40C6FC5254B2F441, GROUP_NAME, "count_python_s_40c6fc5254b2f441")]
    #[bench::empty(args = (0usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::space_run(args = (8usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::alternating(args = (10usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40c6fc5254b2f441)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40c6fc5254b2f441)]
    fn native_40c6fc5254b2f441(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40c6fc5254b2f441"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40c6fc5254b2f441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_40C6FC5254B2F441, GROUP_NAME, "count_rust_s_40c6fc5254b2f441")]
    #[bench::empty(args = (0usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40c6fc5254b2f441)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40c6fc5254b2f441)]
    fn rust_40c6fc5254b2f441(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40c6fc5254b2f441"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40c6fc5254b2f441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40C6FC5254B2F441,
        GROUP_NAME,
        "count_rust_s_40c6fc5254b2f441"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40c6fc5254b2f441)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40c6fc5254b2f441)]
    fn reference_40c6fc5254b2f441(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40c6fc5254b2f441"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5526a9bdfb1d2770(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5526A9BDFB1D2770,
        GROUP_NAME,
        "count_rust_u3400_u9fff_5526a9bdfb1d2770"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5526a9bdfb1d2770)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5526a9bdfb1d2770)]
    fn rust_5526a9bdfb1d2770(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5526a9bdfb1d2770"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5526a9bdfb1d2770(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5526A9BDFB1D2770,
        GROUP_NAME,
        "count_rust_u3400_u9fff_5526a9bdfb1d2770"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5526a9bdfb1d2770)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5526a9bdfb1d2770)]
    fn reference_5526a9bdfb1d2770(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5526a9bdfb1d2770"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bb7012873ccf5f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BB7012873CCF5F2,
        GROUP_NAME,
        "count_rust_pattern_5bb7012873ccf5f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bb7012873ccf5f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bb7012873ccf5f2)]
    fn rust_5bb7012873ccf5f2(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bb7012873ccf5f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bb7012873ccf5f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BB7012873CCF5F2,
        GROUP_NAME,
        "count_rust_pattern_5bb7012873ccf5f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bb7012873ccf5f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bb7012873ccf5f2)]
    fn reference_5bb7012873ccf5f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bb7012873ccf5f2"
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
                criterion::BenchmarkId::new(NATIVE_7BDE1DD4DB370756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bde1dd4db370756(regime);
                    bencher.iter(|| native_7bde1dd4db370756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BDE1DD4DB370756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bde1dd4db370756(regime);
                    bencher.iter(|| rust_7bde1dd4db370756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BDE1DD4DB370756.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bde1dd4db370756(regime);
                    bencher.iter(|| reference_7bde1dd4db370756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C370145C2375FAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c370145c2375faf(regime);
                    bencher.iter(|| rust_6c370145c2375faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C370145C2375FAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c370145c2375faf(regime);
                    bencher.iter(|| reference_6c370145c2375faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0497DB7488175BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0497db7488175bea(regime);
                    bencher.iter(|| rust_0497db7488175bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0497DB7488175BEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0497db7488175bea(regime);
                    bencher.iter(|| reference_0497db7488175bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A653D808677B5272.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a653d808677b5272(regime);
                    bencher.iter(|| rust_a653d808677b5272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A653D808677B5272.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a653d808677b5272(regime);
                    bencher.iter(|| reference_a653d808677b5272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0688EB7B99BE28E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0688eb7b99be28e(regime);
                    bencher.iter(|| rust_e0688eb7b99be28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0688EB7B99BE28E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0688eb7b99be28e(regime);
                    bencher.iter(|| reference_e0688eb7b99be28e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF470F8B02C71BC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af470f8b02c71bc7(regime);
                    bencher.iter(|| rust_af470f8b02c71bc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF470F8B02C71BC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af470f8b02c71bc7(regime);
                    bencher.iter(|| reference_af470f8b02c71bc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE7E53A9B6ECC969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee7e53a9b6ecc969(regime);
                    bencher.iter(|| rust_ee7e53a9b6ecc969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE7E53A9B6ECC969.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee7e53a9b6ecc969(regime);
                    bencher.iter(|| reference_ee7e53a9b6ecc969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B51CCF86EAD0528C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b51ccf86ead0528c(regime);
                    bencher.iter(|| rust_b51ccf86ead0528c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B51CCF86EAD0528C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b51ccf86ead0528c(regime);
                    bencher.iter(|| reference_b51ccf86ead0528c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C622F46D5732E53F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c622f46d5732e53f(regime);
                    bencher.iter(|| rust_c622f46d5732e53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C622F46D5732E53F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c622f46d5732e53f(regime);
                    bencher.iter(|| reference_c622f46d5732e53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70EC28587CC56A8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70ec28587cc56a8d(regime);
                    bencher.iter(|| native_70ec28587cc56a8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70EC28587CC56A8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70ec28587cc56a8d(regime);
                    bencher.iter(|| rust_70ec28587cc56a8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70EC28587CC56A8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70ec28587cc56a8d(regime);
                    bencher.iter(|| reference_70ec28587cc56a8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2932C322A8A68A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2932c322a8a68a0(regime);
                    bencher.iter(|| rust_a2932c322a8a68a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2932C322A8A68A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2932c322a8a68a0(regime);
                    bencher.iter(|| reference_a2932c322a8a68a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB969DA342F72175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb969da342f72175(regime);
                    bencher.iter(|| rust_fb969da342f72175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB969DA342F72175.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb969da342f72175(regime);
                    bencher.iter(|| reference_fb969da342f72175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_839AEC7DEFA8B150.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_839aec7defa8b150(regime);
                    bencher.iter(|| rust_839aec7defa8b150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_839AEC7DEFA8B150.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_839aec7defa8b150(regime);
                    bencher.iter(|| reference_839aec7defa8b150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E48B2DF87142AD9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e48b2df87142ad9f(regime);
                    bencher.iter(|| rust_e48b2df87142ad9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E48B2DF87142AD9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e48b2df87142ad9f(regime);
                    bencher.iter(|| reference_e48b2df87142ad9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DFE7820F9D0B920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dfe7820f9d0b920(regime);
                    bencher.iter(|| rust_4dfe7820f9d0b920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DFE7820F9D0B920.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dfe7820f9d0b920(regime);
                    bencher.iter(|| reference_4dfe7820f9d0b920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_590585BE34BA9889.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_590585be34ba9889(regime);
                    bencher.iter(|| rust_590585be34ba9889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_590585BE34BA9889.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_590585be34ba9889(regime);
                    bencher.iter(|| reference_590585be34ba9889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C4298B760FC8923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c4298b760fc8923(regime);
                    bencher.iter(|| rust_6c4298b760fc8923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C4298B760FC8923.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c4298b760fc8923(regime);
                    bencher.iter(|| reference_6c4298b760fc8923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E641B4E23ECE0FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e641b4e23ece0fb(regime);
                    bencher.iter(|| rust_8e641b4e23ece0fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E641B4E23ECE0FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e641b4e23ece0fb(regime);
                    bencher.iter(|| reference_8e641b4e23ece0fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B13E3D39D7C2519.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b13e3d39d7c2519(regime);
                    bencher.iter(|| rust_9b13e3d39d7c2519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B13E3D39D7C2519.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b13e3d39d7c2519(regime);
                    bencher.iter(|| reference_9b13e3d39d7c2519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E61D9C1904665745.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e61d9c1904665745(regime);
                    bencher.iter(|| rust_e61d9c1904665745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E61D9C1904665745.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e61d9c1904665745(regime);
                    bencher.iter(|| reference_e61d9c1904665745(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2464E210A2C5902A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2464e210a2c5902a(regime);
                    bencher.iter(|| rust_2464e210a2c5902a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2464E210A2C5902A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2464e210a2c5902a(regime);
                    bencher.iter(|| reference_2464e210a2c5902a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0029EBC8A6B6F3FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0029ebc8a6b6f3fb(regime);
                    bencher.iter(|| rust_0029ebc8a6b6f3fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0029EBC8A6B6F3FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0029ebc8a6b6f3fb(regime);
                    bencher.iter(|| reference_0029ebc8a6b6f3fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_046A5B6FFF8546F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_046a5b6fff8546f0(regime);
                    bencher.iter(|| rust_046a5b6fff8546f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_046A5B6FFF8546F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_046a5b6fff8546f0(regime);
                    bencher.iter(|| reference_046a5b6fff8546f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B06728B26C23C00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b06728b26c23c00(regime);
                    bencher.iter(|| native_1b06728b26c23c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B06728B26C23C00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b06728b26c23c00(regime);
                    bencher.iter(|| rust_1b06728b26c23c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B06728B26C23C00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b06728b26c23c00(regime);
                    bencher.iter(|| reference_1b06728b26c23c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F0A8EB09F486E44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f0a8eb09f486e44(regime);
                    bencher.iter(|| rust_1f0a8eb09f486e44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F0A8EB09F486E44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f0a8eb09f486e44(regime);
                    bencher.iter(|| reference_1f0a8eb09f486e44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20B53107C864CDCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20b53107c864cdcc(regime);
                    bencher.iter(|| rust_20b53107c864cdcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20B53107C864CDCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20b53107c864cdcc(regime);
                    bencher.iter(|| reference_20b53107c864cdcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23E160B22FE0C792.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23e160b22fe0c792(regime);
                    bencher.iter(|| rust_23e160b22fe0c792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23E160B22FE0C792.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23e160b22fe0c792(regime);
                    bencher.iter(|| reference_23e160b22fe0c792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35E476D59A2CFB01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35e476d59a2cfb01(regime);
                    bencher.iter(|| rust_35e476d59a2cfb01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35E476D59A2CFB01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35e476d59a2cfb01(regime);
                    bencher.iter(|| reference_35e476d59a2cfb01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E3AECEA9434CAD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e3aecea9434cad8(regime);
                    bencher.iter(|| rust_3e3aecea9434cad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E3AECEA9434CAD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e3aecea9434cad8(regime);
                    bencher.iter(|| reference_3e3aecea9434cad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40C6FC5254B2F441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40c6fc5254b2f441(regime);
                    bencher.iter(|| native_40c6fc5254b2f441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40C6FC5254B2F441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40c6fc5254b2f441(regime);
                    bencher.iter(|| rust_40c6fc5254b2f441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40C6FC5254B2F441.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40c6fc5254b2f441(regime);
                    bencher.iter(|| reference_40c6fc5254b2f441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5526A9BDFB1D2770.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5526a9bdfb1d2770(regime);
                    bencher.iter(|| rust_5526a9bdfb1d2770(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5526A9BDFB1D2770.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5526a9bdfb1d2770(regime);
                    bencher.iter(|| reference_5526a9bdfb1d2770(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BB7012873CCF5F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bb7012873ccf5f2(regime);
                    bencher.iter(|| rust_5bb7012873ccf5f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BB7012873CCF5F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bb7012873ccf5f2(regime);
                    bencher.iter(|| reference_5bb7012873ccf5f2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7BDE1DD4DB370756 , RUST_7BDE1DD4DB370756 , REFERENCE_7BDE1DD4DB370756 , RUST_6C370145C2375FAF , REFERENCE_6C370145C2375FAF , RUST_0497DB7488175BEA , REFERENCE_0497DB7488175BEA , RUST_A653D808677B5272 , REFERENCE_A653D808677B5272 , RUST_E0688EB7B99BE28E , REFERENCE_E0688EB7B99BE28E , RUST_AF470F8B02C71BC7 , REFERENCE_AF470F8B02C71BC7 , RUST_EE7E53A9B6ECC969 , REFERENCE_EE7E53A9B6ECC969 , RUST_B51CCF86EAD0528C , REFERENCE_B51CCF86EAD0528C , RUST_C622F46D5732E53F , REFERENCE_C622F46D5732E53F , NATIVE_70EC28587CC56A8D , RUST_70EC28587CC56A8D , REFERENCE_70EC28587CC56A8D , RUST_A2932C322A8A68A0 , REFERENCE_A2932C322A8A68A0 , RUST_FB969DA342F72175 , REFERENCE_FB969DA342F72175 , RUST_839AEC7DEFA8B150 , REFERENCE_839AEC7DEFA8B150 , RUST_E48B2DF87142AD9F , REFERENCE_E48B2DF87142AD9F , RUST_4DFE7820F9D0B920 , REFERENCE_4DFE7820F9D0B920 , RUST_590585BE34BA9889 , REFERENCE_590585BE34BA9889 , RUST_6C4298B760FC8923 , REFERENCE_6C4298B760FC8923 , RUST_8E641B4E23ECE0FB , REFERENCE_8E641B4E23ECE0FB , RUST_9B13E3D39D7C2519 , REFERENCE_9B13E3D39D7C2519 , RUST_E61D9C1904665745 , REFERENCE_E61D9C1904665745 , RUST_2464E210A2C5902A , REFERENCE_2464E210A2C5902A , RUST_0029EBC8A6B6F3FB , REFERENCE_0029EBC8A6B6F3FB , RUST_046A5B6FFF8546F0 , REFERENCE_046A5B6FFF8546F0 , NATIVE_1B06728B26C23C00 , RUST_1B06728B26C23C00 , REFERENCE_1B06728B26C23C00 , RUST_1F0A8EB09F486E44 , REFERENCE_1F0A8EB09F486E44 , RUST_20B53107C864CDCC , REFERENCE_20B53107C864CDCC , RUST_23E160B22FE0C792 , REFERENCE_23E160B22FE0C792 , RUST_35E476D59A2CFB01 , REFERENCE_35E476D59A2CFB01 , RUST_3E3AECEA9434CAD8 , REFERENCE_3E3AECEA9434CAD8 , NATIVE_40C6FC5254B2F441 , RUST_40C6FC5254B2F441 , REFERENCE_40C6FC5254B2F441 , RUST_5526A9BDFB1D2770 , REFERENCE_5526A9BDFB1D2770 , RUST_5BB7012873CCF5F2 , REFERENCE_5BB7012873CCF5F2] , } , } ,);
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
