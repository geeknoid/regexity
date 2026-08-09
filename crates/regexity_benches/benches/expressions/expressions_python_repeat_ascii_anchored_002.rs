//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_anchored_002";
regexity::regex!(
    Native0,
    "^sensor_i2c_change_addr\\(0x([0-9a-fA-F]+)\\);?",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^sensor_i2c_change_addr\\(0x([0-9a-fA-F]+)\\);?",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\AM([0-9]{2,3})", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\AM([0-9]{2,3})", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\AFrom ([0-9a-fA-F]{40,64}) ", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\AFrom ([0-9a-fA-F]{40,64}) ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^arn:aws:s3::(?P<account>[0-9]{12}):accesspoint[:/](?P<alias>[a-zA-Z0-9]+\\.mrap)$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^arn:aws:s3::(?P<account>[0-9]{12}):accesspoint[:/](?P<alias>[a-zA-Z0-9]+\\.mrap)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^X-Amz-Checksum-([a-z0-9]*)$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^X-Amz-Checksum-([a-z0-9]*)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^-D[A-Za-z0-9_]+=<options\\.[a-zA-Z0-9_]+>$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^-D[A-Za-z0-9_]+=<options\\.[a-zA-Z0-9_]+>$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^-[0-9A-Za-z_-]{10}$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^-[0-9A-Za-z_-]{10}$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^0x[0-9a-fA-F]{40}$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^0x[0-9a-fA-F]{40}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^sha256:[0-9a-f]{64}$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^sha256:[0-9a-f]{64}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^arn:aws:iam::[0-9]{12}:user/[A-Za-z0-9/+=,.@_-]+$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^arn:aws:iam::[0-9]{12}:user/[A-Za-z0-9/+=,.@_-]+$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^VERSION_ID=\"?([0-9]+\\.?[0-9]*)\"?",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^VERSION_ID=\"?([0-9]+\\.?[0-9]*)\"?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^VERSION_ID=\"?[0-9]+\\.?([0-9]*)\"?",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^VERSION_ID=\"?[0-9]+\\.?([0-9]*)\"?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^## Examples?[ \\t]*$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^## Examples?[ \\t]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^file://(?:localhost)?/", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^file://(?:localhost)?/", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\<([a-zA-Z0-9_\\-\\.]+) object at 0x[a-fA-F0-9]+\\>",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\<([a-zA-Z0-9_\\-\\.]+) object at 0x[a-fA-F0-9]+\\>",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\b([A-Z]{2,6})\\b", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\b([A-Z]{2,6})\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b[a-zA-Z0-9][a-zA-Z0-9._-]*\\b",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\b[a-zA-Z0-9][a-zA-Z0-9._-]*\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\bAKIA[0-9A-Z]{16,}", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\bAKIA[0-9A-Z]{16,}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\bghp_[A-Za-z0-9]{20,}", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\bghp_[A-Za-z0-9]{20,}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\bxoxb-[A-Za-z0-9\\-]{20,}", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\bxoxb-[A-Za-z0-9\\-]{20,}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\bG_[A-Z_]+\\b", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\bG_[A-Z_]+\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\beyJ[A-Za-z0-9_\\-]+\\.eyJ[A-Za-z0-9_\\-]+\\.[A-Za-z0-9_\\-]+",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\beyJ[A-Za-z0-9_\\-]+\\.eyJ[A-Za-z0-9_\\-]+\\.[A-Za-z0-9_\\-]+",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\bAIza[A-Za-z0-9_\\-]{35}\\b", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\bAIza[A-Za-z0-9_\\-]{35}\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[a-zA-Z][a-zA-Z0-9_-]*$", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[a-zA-Z][a-zA-Z0-9_-]*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[0-9][} ]*$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[0-9][} ]*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[a-zA-Z_][a-zA-Z0-9_]*\\b", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[a-zA-Z_][a-zA-Z0-9_]*\\b", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[!-9;-~]+$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[!-9;-~]+$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[A-Z]{2,}s$", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[A-Z]{2,}s$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "([0-9a-f]){8}$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "([0-9a-f]){8}$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, " *\\bON\\b *", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, " *\\bON\\b *", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "-py([123]\\.?[0-9]?)$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "-py([123]\\.?[0-9]?)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\[[a-zA-Z0-9\\._]*\\]$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\[[a-zA-Z0-9\\._]*\\]$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14968usize,
        id: "059118de9216ed94",
        pattern: "^sensor_i2c_change_addr\\(0x([0-9a-fA-F]+)\\);?",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L31",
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
        index: 15563usize,
        id: "ea295e4367faa783",
        pattern: "\\AM([0-9]{2,3})",
        engine: "Python re",
        url: "https://github.com/nwjs/chromium.src/blob/ff3a0fee33accb70b2ad36a27eb5e6dd7c4a7a06/tools/metrics/histograms/generate_expired_histograms_array.py#L37",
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
        index: 15526usize,
        id: "b30f935ab9fef243",
        pattern: "\\AFrom ([0-9a-fA-F]{40,64}) ",
        engine: "Python re",
        url: "https://github.com/purseclab/kernelcveanalysis/blob/4dddf4aa992a78b9f48193b571747a0a51355a34/ingots_tools/kpatch/lpe_dataset/checkpoints/2026-08-19_before_commit_tree_field/extract_fix_commits.py#L47",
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
        index: 12385usize,
        id: "f168dd3a1891af33",
        pattern: "^arn:aws:s3::(?P<account>[0-9]{12}):accesspoint[:/](?P<alias>[a-zA-Z0-9]+\\.mrap)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/s3/utils.py#L877",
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
        index: 10900usize,
        id: "274909f44f1964fc",
        pattern: "^X-Amz-Checksum-([a-z0-9]*)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/utils.py#L188",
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
        index: 15335usize,
        id: "d68404a6534cb4f7",
        pattern: "^-D[A-Za-z0-9_]+=<options\\.[a-zA-Z0-9_]+>$",
        engine: "Python re",
        url: "https://github.com/shakfu/buildgen/blob/f33732d177702ac20e8b4151b6b231952673a699/src/buildgen/cli/commands.py#L643",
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
        index: 10356usize,
        id: "18d7781cf3345d59",
        pattern: "^-[0-9A-Za-z_-]{10}$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L897",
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
        index: 15515usize,
        id: "2242451b149ff14d",
        pattern: "^0x[0-9a-fA-F]{40}$",
        engine: "Python re",
        url: "https://github.com/mihsan02/prima-ojk/blob/8a1e7ee7e85c4fc137036b265822b002e34f135a/prima-backend/app.py#L276",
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
        index: 15072usize,
        id: "6280fc0563e76554",
        pattern: "^sha256:[0-9a-f]{64}$",
        engine: "Python re",
        url: "https://github.com/vllm-project/semantic-router/blob/2d3e315b04148ae8ba2ff99b7618ddc172a3fd37/src/vllm-sr/cli/recipe_topology_contract.py#L14",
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
        index: 12384usize,
        id: "f461f86d6f412201",
        pattern: "^arn:aws:iam::[0-9]{12}:user/[A-Za-z0-9/+=,.@_-]+$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/codedeploy/utils.py#L98",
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
        index: 10892usize,
        id: "16f811d7293a73b3",
        pattern: "^VERSION_ID=\"?([0-9]+\\.?[0-9]*)\"?",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L278",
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
        index: 10893usize,
        id: "c1b3c201f3f543d3",
        pattern: "^VERSION_ID=\"?[0-9]+\\.?([0-9]*)\"?",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L283",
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
        index: 15359usize,
        id: "ea35dd1ecea9ff41",
        pattern: "^## Examples?[ \\t]*$",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L805",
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
        index: 12511usize,
        id: "3c9b6c56ce7e9be0",
        pattern: "^file://(?:localhost)?/",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/downloader/external.py#L508",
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
        index: 15169usize,
        id: "476661dc73f936a4",
        pattern: "\\<([a-zA-Z0-9_\\-\\.]+) object at 0x[a-fA-F0-9]+\\>",
        engine: "Python re",
        url: "https://github.com/mutuiris/eco-support-system/blob/1cac7ff5f477b5be0e323395225df8a0376b7126/server/venv/Lib/site-packages/google/protobuf/internal/_parameterized.py#L138",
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
        index: 15521usize,
        id: "8e99b975e56c376e",
        pattern: "\\b([A-Z]{2,6})\\b",
        engine: "Python re",
        url: "https://github.com/AlexBramall/claude-code-skills/blob/e8affef3cb029267859e24c4538a78adc6f45caa/business-operations/skills/knowledge-ops/scripts/kb_ingester.py#L36",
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
        index: 7836usize,
        id: "f832d5e829dbfc7f",
        pattern: "\\b[a-zA-Z0-9][a-zA-Z0-9._-]*\\b",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_tokenizer.py#L88",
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
        index: 14998usize,
        id: "6effc432ed2dc684",
        pattern: "\\bAKIA[0-9A-Z]{16,}",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L21",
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
        index: 14997usize,
        id: "d276109216d26f1d",
        pattern: "\\bghp_[A-Za-z0-9]{20,}",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L20",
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
        index: 14999usize,
        id: "d7632760acfd1618",
        pattern: "\\bxoxb-[A-Za-z0-9\\-]{20,}",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L22",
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
        index: 15122usize,
        id: "2d5678f897cf729d",
        pattern: "\\bG_[A-Z_]+\\b",
        engine: "Python re",
        url: "https://github.com/robford-brookai/pulse/blob/148d467d8582d92849fff2a1c44ba03fc90ba2b3/scripts/workflow.py#L39",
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
        index: 15001usize,
        id: "829ec67fa258bbbc",
        pattern: "\\beyJ[A-Za-z0-9_\\-]+\\.eyJ[A-Za-z0-9_\\-]+\\.[A-Za-z0-9_\\-]+",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L27",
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
        index: 15000usize,
        id: "732e57ef16a1014e",
        pattern: "\\bAIza[A-Za-z0-9_\\-]{35}\\b",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L24",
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
        index: 6176usize,
        id: "7d768e9b42628219",
        pattern: "[a-zA-Z][a-zA-Z0-9_-]*$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magic_arguments.py#L94",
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
        index: 5495usize,
        id: "9880243ce29ddfda",
        pattern: "[0-9][} ]*$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/printing/latex.py#L122",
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
        index: 6189usize,
        id: "666d5302b378e691",
        pattern: "[a-zA-Z_][a-zA-Z0-9_]*\\b",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/cpp/_ids.py#L260",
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
        index: 5322usize,
        id: "95772795e9598b69",
        pattern: "[!-9;-~]+$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/_policybase.py#L19",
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
        index: 5580usize,
        id: "7cc305a4d2fe3b8c",
        pattern: "[A-Z]{2,}s$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/__init__.py#L33",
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
        index: 2341usize,
        id: "a68a246687df1c6e",
        pattern: "([0-9a-f]){8}$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/network/generic_bsd.py#L230",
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
        index: 134usize,
        id: "0164bd7d2fd57c08",
        pattern: " *\\bON\\b *",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2758",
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
        index: 3402usize,
        id: "fc2cf7f63524d8ac",
        pattern: "-py([123]\\.?[0-9]?)$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/index/package_finder.py#L125",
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
        index: 15530usize,
        id: "b154015aa4a38da8",
        pattern: "\\[[a-zA-Z0-9\\._]*\\]$",
        engine: "Python re",
        url: "https://github.com/shefat2002/Emart_Plus/blob/f8ba3ab5c13e9e8e1a37143f5de8de591ed01f57/functions/venv/Lib/site-packages/google/protobuf/json_format.py#L51",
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
    fn setup_native_059118de9216ed94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_059118DE9216ED94,
        GROUP_NAME,
        "count_python_sensor_i2c_change_addr_059118de9216ed94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_059118de9216ed94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_059118de9216ed94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_059118de9216ed94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_059118de9216ed94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_059118de9216ed94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_059118de9216ed94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_059118de9216ed94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_059118de9216ed94)]
    #[bench::space_run(args = (8usize), setup = setup_native_059118de9216ed94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_059118de9216ed94)]
    #[bench::alternating(args = (10usize), setup = setup_native_059118de9216ed94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_059118de9216ed94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_059118de9216ed94)]
    fn native_059118de9216ed94(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_059118de9216ed94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_059118de9216ed94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_059118DE9216ED94,
        GROUP_NAME,
        "count_rust_sensor_i2c_change_addr_059118de9216ed94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_059118de9216ed94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_059118de9216ed94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_059118de9216ed94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_059118de9216ed94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_059118de9216ed94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_059118de9216ed94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_059118de9216ed94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_059118de9216ed94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_059118de9216ed94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_059118de9216ed94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_059118de9216ed94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_059118de9216ed94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_059118de9216ed94)]
    fn rust_059118de9216ed94(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_059118de9216ed94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_059118de9216ed94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_059118DE9216ED94,
        GROUP_NAME,
        "count_rust_sensor_i2c_change_addr_059118de9216ed94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_059118de9216ed94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_059118de9216ed94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_059118de9216ed94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_059118de9216ed94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_059118de9216ed94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_059118de9216ed94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_059118de9216ed94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_059118de9216ed94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_059118de9216ed94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_059118de9216ed94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_059118de9216ed94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_059118de9216ed94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_059118de9216ed94)]
    fn reference_059118de9216ed94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_059118de9216ed94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea295e4367faa783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA295E4367FAA783,
        GROUP_NAME,
        "count_python_am_0_9_2_ea295e4367faa783"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea295e4367faa783)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea295e4367faa783)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea295e4367faa783)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea295e4367faa783)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea295e4367faa783)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea295e4367faa783)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea295e4367faa783)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea295e4367faa783)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea295e4367faa783)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea295e4367faa783)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea295e4367faa783)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea295e4367faa783)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea295e4367faa783)]
    fn native_ea295e4367faa783(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea295e4367faa783"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea295e4367faa783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA295E4367FAA783,
        GROUP_NAME,
        "count_rust_am_0_9_2_ea295e4367faa783"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea295e4367faa783)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea295e4367faa783)]
    fn rust_ea295e4367faa783(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea295e4367faa783"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea295e4367faa783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA295E4367FAA783,
        GROUP_NAME,
        "count_rust_am_0_9_2_ea295e4367faa783"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea295e4367faa783)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea295e4367faa783)]
    fn reference_ea295e4367faa783(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea295e4367faa783"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b30f935ab9fef243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B30F935AB9FEF243,
        GROUP_NAME,
        "count_rust_afrom_0_9a_fa_b30f935ab9fef243"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b30f935ab9fef243)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b30f935ab9fef243)]
    fn rust_b30f935ab9fef243(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b30f935ab9fef243"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b30f935ab9fef243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B30F935AB9FEF243,
        GROUP_NAME,
        "count_rust_afrom_0_9a_fa_b30f935ab9fef243"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b30f935ab9fef243)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b30f935ab9fef243)]
    fn reference_b30f935ab9fef243(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b30f935ab9fef243"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f168dd3a1891af33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F168DD3A1891AF33,
        GROUP_NAME,
        "count_python_arn_aws_s3_p_f168dd3a1891af33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::space_run(args = (8usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::alternating(args = (10usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f168dd3a1891af33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f168dd3a1891af33)]
    fn native_f168dd3a1891af33(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f168dd3a1891af33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f168dd3a1891af33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F168DD3A1891AF33,
        GROUP_NAME,
        "count_rust_arn_aws_s3_p_f168dd3a1891af33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f168dd3a1891af33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f168dd3a1891af33)]
    fn rust_f168dd3a1891af33(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f168dd3a1891af33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f168dd3a1891af33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F168DD3A1891AF33,
        GROUP_NAME,
        "count_rust_arn_aws_s3_p_f168dd3a1891af33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f168dd3a1891af33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f168dd3a1891af33)]
    fn reference_f168dd3a1891af33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f168dd3a1891af33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_274909f44f1964fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_274909F44F1964FC,
        GROUP_NAME,
        "count_python_x_amz_checksum_a_274909f44f1964fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_274909f44f1964fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_274909f44f1964fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_274909f44f1964fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_274909f44f1964fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_274909f44f1964fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_274909f44f1964fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_274909f44f1964fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_274909f44f1964fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_274909f44f1964fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_274909f44f1964fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_274909f44f1964fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_274909f44f1964fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_274909f44f1964fc)]
    fn native_274909f44f1964fc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_274909f44f1964fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_274909f44f1964fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_274909F44F1964FC,
        GROUP_NAME,
        "count_rust_x_amz_checksum_a_274909f44f1964fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_274909f44f1964fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_274909f44f1964fc)]
    fn rust_274909f44f1964fc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_274909f44f1964fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_274909f44f1964fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_274909F44F1964FC,
        GROUP_NAME,
        "count_rust_x_amz_checksum_a_274909f44f1964fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_274909f44f1964fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_274909f44f1964fc)]
    fn reference_274909f44f1964fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_274909f44f1964fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d68404a6534cb4f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D68404A6534CB4F7,
        GROUP_NAME,
        "count_python_d_a_za_z0_d68404a6534cb4f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d68404a6534cb4f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d68404a6534cb4f7)]
    fn native_d68404a6534cb4f7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d68404a6534cb4f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d68404a6534cb4f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D68404A6534CB4F7,
        GROUP_NAME,
        "count_rust_d_a_za_z0_d68404a6534cb4f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d68404a6534cb4f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d68404a6534cb4f7)]
    fn rust_d68404a6534cb4f7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d68404a6534cb4f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d68404a6534cb4f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D68404A6534CB4F7,
        GROUP_NAME,
        "count_rust_d_a_za_z0_d68404a6534cb4f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d68404a6534cb4f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d68404a6534cb4f7)]
    fn reference_d68404a6534cb4f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d68404a6534cb4f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18d7781cf3345d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18D7781CF3345D59,
        GROUP_NAME,
        "count_python_0_9a_za_z_18d7781cf3345d59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::space_run(args = (8usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::alternating(args = (10usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18d7781cf3345d59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18d7781cf3345d59)]
    fn native_18d7781cf3345d59(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18d7781cf3345d59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18d7781cf3345d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18D7781CF3345D59,
        GROUP_NAME,
        "count_rust_0_9a_za_z_18d7781cf3345d59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18d7781cf3345d59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18d7781cf3345d59)]
    fn rust_18d7781cf3345d59(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18d7781cf3345d59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18d7781cf3345d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18D7781CF3345D59,
        GROUP_NAME,
        "count_rust_0_9a_za_z_18d7781cf3345d59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18d7781cf3345d59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18d7781cf3345d59)]
    fn reference_18d7781cf3345d59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18d7781cf3345d59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2242451b149ff14d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2242451B149FF14D,
        GROUP_NAME,
        "count_python_0x_0_9a_fa_2242451b149ff14d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2242451b149ff14d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2242451b149ff14d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2242451b149ff14d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2242451b149ff14d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2242451b149ff14d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2242451b149ff14d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2242451b149ff14d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2242451b149ff14d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2242451b149ff14d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2242451b149ff14d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2242451b149ff14d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2242451b149ff14d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2242451b149ff14d)]
    fn native_2242451b149ff14d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2242451b149ff14d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2242451b149ff14d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2242451B149FF14D,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_2242451b149ff14d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2242451b149ff14d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2242451b149ff14d)]
    fn rust_2242451b149ff14d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2242451b149ff14d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2242451b149ff14d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2242451B149FF14D,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_2242451b149ff14d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2242451b149ff14d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2242451b149ff14d)]
    fn reference_2242451b149ff14d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2242451b149ff14d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6280fc0563e76554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6280FC0563E76554,
        GROUP_NAME,
        "count_python_sha256_0_9a_f_6280fc0563e76554"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6280fc0563e76554)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6280fc0563e76554)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6280fc0563e76554)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6280fc0563e76554)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6280fc0563e76554)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6280fc0563e76554)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6280fc0563e76554)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6280fc0563e76554)]
    #[bench::space_run(args = (8usize), setup = setup_native_6280fc0563e76554)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6280fc0563e76554)]
    #[bench::alternating(args = (10usize), setup = setup_native_6280fc0563e76554)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6280fc0563e76554)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6280fc0563e76554)]
    fn native_6280fc0563e76554(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6280fc0563e76554"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6280fc0563e76554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6280FC0563E76554,
        GROUP_NAME,
        "count_rust_sha256_0_9a_f_6280fc0563e76554"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6280fc0563e76554)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6280fc0563e76554)]
    fn rust_6280fc0563e76554(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6280fc0563e76554"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6280fc0563e76554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6280FC0563E76554,
        GROUP_NAME,
        "count_rust_sha256_0_9a_f_6280fc0563e76554"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6280fc0563e76554)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6280fc0563e76554)]
    fn reference_6280fc0563e76554(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6280fc0563e76554"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f461f86d6f412201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F461F86D6F412201,
        GROUP_NAME,
        "count_python_arn_aws_iam_0_f461f86d6f412201"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f461f86d6f412201)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f461f86d6f412201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f461f86d6f412201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f461f86d6f412201)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f461f86d6f412201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f461f86d6f412201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f461f86d6f412201)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f461f86d6f412201)]
    #[bench::space_run(args = (8usize), setup = setup_native_f461f86d6f412201)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f461f86d6f412201)]
    #[bench::alternating(args = (10usize), setup = setup_native_f461f86d6f412201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f461f86d6f412201)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f461f86d6f412201)]
    fn native_f461f86d6f412201(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f461f86d6f412201"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f461f86d6f412201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F461F86D6F412201,
        GROUP_NAME,
        "count_rust_arn_aws_iam_0_f461f86d6f412201"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f461f86d6f412201)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f461f86d6f412201)]
    fn rust_f461f86d6f412201(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f461f86d6f412201"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f461f86d6f412201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F461F86D6F412201,
        GROUP_NAME,
        "count_rust_arn_aws_iam_0_f461f86d6f412201"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f461f86d6f412201)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f461f86d6f412201)]
    fn reference_f461f86d6f412201(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f461f86d6f412201"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16f811d7293a73b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16F811D7293A73B3,
        GROUP_NAME,
        "count_rust_version_id_0_9_16f811d7293a73b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16f811d7293a73b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16f811d7293a73b3)]
    fn rust_16f811d7293a73b3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16f811d7293a73b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16f811d7293a73b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16F811D7293A73B3,
        GROUP_NAME,
        "count_rust_version_id_0_9_16f811d7293a73b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16f811d7293a73b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16f811d7293a73b3)]
    fn reference_16f811d7293a73b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16f811d7293a73b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1b3c201f3f543d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1B3C201F3F543D3,
        GROUP_NAME,
        "count_rust_version_id_0_9_c1b3c201f3f543d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1b3c201f3f543d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1b3c201f3f543d3)]
    fn rust_c1b3c201f3f543d3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1b3c201f3f543d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1b3c201f3f543d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1B3C201F3F543D3,
        GROUP_NAME,
        "count_rust_version_id_0_9_c1b3c201f3f543d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1b3c201f3f543d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1b3c201f3f543d3)]
    fn reference_c1b3c201f3f543d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1b3c201f3f543d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea35dd1ecea9ff41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA35DD1ECEA9FF41,
        GROUP_NAME,
        "count_python_examples_t_ea35dd1ecea9ff41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea35dd1ecea9ff41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea35dd1ecea9ff41)]
    fn native_ea35dd1ecea9ff41(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea35dd1ecea9ff41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea35dd1ecea9ff41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA35DD1ECEA9FF41,
        GROUP_NAME,
        "count_rust_examples_t_ea35dd1ecea9ff41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea35dd1ecea9ff41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea35dd1ecea9ff41)]
    fn rust_ea35dd1ecea9ff41(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea35dd1ecea9ff41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea35dd1ecea9ff41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA35DD1ECEA9FF41,
        GROUP_NAME,
        "count_rust_examples_t_ea35dd1ecea9ff41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea35dd1ecea9ff41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea35dd1ecea9ff41)]
    fn reference_ea35dd1ecea9ff41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea35dd1ecea9ff41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c9b6c56ce7e9be0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C9B6C56CE7E9BE0,
        GROUP_NAME,
        "count_rust_file_localhost_3c9b6c56ce7e9be0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c9b6c56ce7e9be0)]
    fn rust_3c9b6c56ce7e9be0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c9b6c56ce7e9be0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c9b6c56ce7e9be0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C9B6C56CE7E9BE0,
        GROUP_NAME,
        "count_rust_file_localhost_3c9b6c56ce7e9be0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c9b6c56ce7e9be0)]
    fn reference_3c9b6c56ce7e9be0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c9b6c56ce7e9be0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_476661dc73f936a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_476661DC73F936A4,
        GROUP_NAME,
        "count_python_a_za_z0_9_476661dc73f936a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_476661dc73f936a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_476661dc73f936a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_476661dc73f936a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_476661dc73f936a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_476661dc73f936a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_476661dc73f936a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_476661dc73f936a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_476661dc73f936a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_476661dc73f936a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_476661dc73f936a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_476661dc73f936a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_476661dc73f936a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_476661dc73f936a4)]
    fn native_476661dc73f936a4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_476661dc73f936a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_476661dc73f936a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_476661DC73F936A4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_476661dc73f936a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_476661dc73f936a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_476661dc73f936a4)]
    fn rust_476661dc73f936a4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_476661dc73f936a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_476661dc73f936a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_476661DC73F936A4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_476661dc73f936a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_476661dc73f936a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_476661dc73f936a4)]
    fn reference_476661dc73f936a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_476661dc73f936a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e99b975e56c376e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E99B975E56C376E,
        GROUP_NAME,
        "count_python_b_a_z_2_8e99b975e56c376e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e99b975e56c376e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e99b975e56c376e)]
    fn native_8e99b975e56c376e(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e99b975e56c376e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e99b975e56c376e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E99B975E56C376E,
        GROUP_NAME,
        "count_rust_b_a_z_2_8e99b975e56c376e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e99b975e56c376e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e99b975e56c376e)]
    fn rust_8e99b975e56c376e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e99b975e56c376e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e99b975e56c376e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E99B975E56C376E,
        GROUP_NAME,
        "count_rust_b_a_z_2_8e99b975e56c376e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e99b975e56c376e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e99b975e56c376e)]
    fn reference_8e99b975e56c376e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e99b975e56c376e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f832d5e829dbfc7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F832D5E829DBFC7F,
        GROUP_NAME,
        "count_python_b_a_za_z0_f832d5e829dbfc7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f832d5e829dbfc7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f832d5e829dbfc7f)]
    fn native_f832d5e829dbfc7f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f832d5e829dbfc7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f832d5e829dbfc7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F832D5E829DBFC7F,
        GROUP_NAME,
        "count_rust_b_a_za_z0_f832d5e829dbfc7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f832d5e829dbfc7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f832d5e829dbfc7f)]
    fn rust_f832d5e829dbfc7f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f832d5e829dbfc7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f832d5e829dbfc7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F832D5E829DBFC7F,
        GROUP_NAME,
        "count_rust_b_a_za_z0_f832d5e829dbfc7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f832d5e829dbfc7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f832d5e829dbfc7f)]
    fn reference_f832d5e829dbfc7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f832d5e829dbfc7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6effc432ed2dc684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EFFC432ED2DC684,
        GROUP_NAME,
        "count_python_bakia_0_9a_z_6effc432ed2dc684"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::space_run(args = (8usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::alternating(args = (10usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6effc432ed2dc684)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6effc432ed2dc684)]
    fn native_6effc432ed2dc684(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6effc432ed2dc684"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6effc432ed2dc684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EFFC432ED2DC684,
        GROUP_NAME,
        "count_rust_bakia_0_9a_z_6effc432ed2dc684"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6effc432ed2dc684)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6effc432ed2dc684)]
    fn rust_6effc432ed2dc684(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6effc432ed2dc684"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6effc432ed2dc684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EFFC432ED2DC684,
        GROUP_NAME,
        "count_rust_bakia_0_9a_z_6effc432ed2dc684"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6effc432ed2dc684)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6effc432ed2dc684)]
    fn reference_6effc432ed2dc684(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6effc432ed2dc684"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d276109216d26f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D276109216D26F1D,
        GROUP_NAME,
        "count_python_bghp_a_za_z0_d276109216d26f1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d276109216d26f1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d276109216d26f1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d276109216d26f1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d276109216d26f1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d276109216d26f1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d276109216d26f1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d276109216d26f1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d276109216d26f1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d276109216d26f1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d276109216d26f1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d276109216d26f1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d276109216d26f1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d276109216d26f1d)]
    fn native_d276109216d26f1d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d276109216d26f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d276109216d26f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D276109216D26F1D,
        GROUP_NAME,
        "count_rust_bghp_a_za_z0_d276109216d26f1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d276109216d26f1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d276109216d26f1d)]
    fn rust_d276109216d26f1d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d276109216d26f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d276109216d26f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D276109216D26F1D,
        GROUP_NAME,
        "count_rust_bghp_a_za_z0_d276109216d26f1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d276109216d26f1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d276109216d26f1d)]
    fn reference_d276109216d26f1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d276109216d26f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7632760acfd1618(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7632760ACFD1618,
        GROUP_NAME,
        "count_python_bxoxb_a_za_z0_d7632760acfd1618"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7632760acfd1618)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7632760acfd1618)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7632760acfd1618)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7632760acfd1618)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7632760acfd1618)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7632760acfd1618)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7632760acfd1618)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7632760acfd1618)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7632760acfd1618)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7632760acfd1618)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7632760acfd1618)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7632760acfd1618)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7632760acfd1618)]
    fn native_d7632760acfd1618(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7632760acfd1618"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7632760acfd1618(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7632760ACFD1618,
        GROUP_NAME,
        "count_rust_bxoxb_a_za_z0_d7632760acfd1618"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7632760acfd1618)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7632760acfd1618)]
    fn rust_d7632760acfd1618(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7632760acfd1618"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7632760acfd1618(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7632760ACFD1618,
        GROUP_NAME,
        "count_rust_bxoxb_a_za_z0_d7632760acfd1618"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7632760acfd1618)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7632760acfd1618)]
    fn reference_d7632760acfd1618(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7632760acfd1618"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d5678f897cf729d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D5678F897CF729D,
        GROUP_NAME,
        "count_python_bg_a_z_b_2d5678f897cf729d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d5678f897cf729d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d5678f897cf729d)]
    fn native_2d5678f897cf729d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d5678f897cf729d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d5678f897cf729d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D5678F897CF729D,
        GROUP_NAME,
        "count_rust_bg_a_z_b_2d5678f897cf729d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d5678f897cf729d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d5678f897cf729d)]
    fn rust_2d5678f897cf729d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d5678f897cf729d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d5678f897cf729d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D5678F897CF729D,
        GROUP_NAME,
        "count_rust_bg_a_z_b_2d5678f897cf729d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d5678f897cf729d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d5678f897cf729d)]
    fn reference_2d5678f897cf729d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d5678f897cf729d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_829ec67fa258bbbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_829EC67FA258BBBC,
        GROUP_NAME,
        "count_python_beyj_a_za_z0_829ec67fa258bbbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::space_run(args = (8usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::alternating(args = (10usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_829ec67fa258bbbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_829ec67fa258bbbc)]
    fn native_829ec67fa258bbbc(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_829ec67fa258bbbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_829ec67fa258bbbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_829EC67FA258BBBC,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_829ec67fa258bbbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_829ec67fa258bbbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_829ec67fa258bbbc)]
    fn rust_829ec67fa258bbbc(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_829ec67fa258bbbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_829ec67fa258bbbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_829EC67FA258BBBC,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_829ec67fa258bbbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_829ec67fa258bbbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_829ec67fa258bbbc)]
    fn reference_829ec67fa258bbbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_829ec67fa258bbbc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_732e57ef16a1014e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_732E57EF16A1014E,
        GROUP_NAME,
        "count_python_baiza_a_za_z0_732e57ef16a1014e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::space_run(args = (8usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::alternating(args = (10usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_732e57ef16a1014e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_732e57ef16a1014e)]
    fn native_732e57ef16a1014e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_732e57ef16a1014e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_732e57ef16a1014e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_732E57EF16A1014E,
        GROUP_NAME,
        "count_rust_baiza_a_za_z0_732e57ef16a1014e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_732e57ef16a1014e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_732e57ef16a1014e)]
    fn rust_732e57ef16a1014e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_732e57ef16a1014e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_732e57ef16a1014e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_732E57EF16A1014E,
        GROUP_NAME,
        "count_rust_baiza_a_za_z0_732e57ef16a1014e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_732e57ef16a1014e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_732e57ef16a1014e)]
    fn reference_732e57ef16a1014e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_732e57ef16a1014e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d768e9b42628219(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D768E9B42628219,
        GROUP_NAME,
        "count_python_a_za_z_a_7d768e9b42628219"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d768e9b42628219)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d768e9b42628219)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d768e9b42628219)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d768e9b42628219)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d768e9b42628219)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d768e9b42628219)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d768e9b42628219)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d768e9b42628219)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d768e9b42628219)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d768e9b42628219)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d768e9b42628219)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d768e9b42628219)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d768e9b42628219)]
    fn native_7d768e9b42628219(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d768e9b42628219"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d768e9b42628219(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D768E9B42628219,
        GROUP_NAME,
        "count_rust_a_za_z_a_7d768e9b42628219"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d768e9b42628219)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d768e9b42628219)]
    fn rust_7d768e9b42628219(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d768e9b42628219"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d768e9b42628219(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D768E9B42628219,
        GROUP_NAME,
        "count_rust_a_za_z_a_7d768e9b42628219"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d768e9b42628219)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d768e9b42628219)]
    fn reference_7d768e9b42628219(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d768e9b42628219"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9880243ce29ddfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9880243CE29DDFDA,
        GROUP_NAME,
        "count_python_0_9_9880243ce29ddfda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::space_run(args = (8usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::alternating(args = (10usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9880243ce29ddfda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9880243ce29ddfda)]
    fn native_9880243ce29ddfda(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9880243ce29ddfda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9880243ce29ddfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9880243CE29DDFDA, GROUP_NAME, "count_rust_0_9_9880243ce29ddfda")]
    #[bench::empty(args = (0usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9880243ce29ddfda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9880243ce29ddfda)]
    fn rust_9880243ce29ddfda(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9880243ce29ddfda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9880243ce29ddfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9880243CE29DDFDA,
        GROUP_NAME,
        "count_rust_0_9_9880243ce29ddfda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9880243ce29ddfda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9880243ce29ddfda)]
    fn reference_9880243ce29ddfda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9880243ce29ddfda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_666d5302b378e691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_666D5302B378E691,
        GROUP_NAME,
        "count_python_a_za_z_a_666d5302b378e691"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_666d5302b378e691)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_666d5302b378e691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_666d5302b378e691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_666d5302b378e691)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_666d5302b378e691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_666d5302b378e691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_666d5302b378e691)]
    #[bench::zero_run(args = (7usize), setup = setup_native_666d5302b378e691)]
    #[bench::space_run(args = (8usize), setup = setup_native_666d5302b378e691)]
    #[bench::newline_run(args = (9usize), setup = setup_native_666d5302b378e691)]
    #[bench::alternating(args = (10usize), setup = setup_native_666d5302b378e691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_666d5302b378e691)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_666d5302b378e691)]
    fn native_666d5302b378e691(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_666d5302b378e691"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_666d5302b378e691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_666D5302B378E691,
        GROUP_NAME,
        "count_rust_a_za_z_a_666d5302b378e691"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_666d5302b378e691)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_666d5302b378e691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_666d5302b378e691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_666d5302b378e691)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_666d5302b378e691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_666d5302b378e691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_666d5302b378e691)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_666d5302b378e691)]
    #[bench::space_run(args = (8usize), setup = setup_rust_666d5302b378e691)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_666d5302b378e691)]
    #[bench::alternating(args = (10usize), setup = setup_rust_666d5302b378e691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_666d5302b378e691)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_666d5302b378e691)]
    fn rust_666d5302b378e691(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_666d5302b378e691"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_666d5302b378e691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_666D5302B378E691,
        GROUP_NAME,
        "count_rust_a_za_z_a_666d5302b378e691"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_666d5302b378e691)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_666d5302b378e691)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_666d5302b378e691)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_666d5302b378e691)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_666d5302b378e691)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_666d5302b378e691)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_666d5302b378e691)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_666d5302b378e691)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_666d5302b378e691)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_666d5302b378e691)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_666d5302b378e691)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_666d5302b378e691)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_666d5302b378e691)]
    fn reference_666d5302b378e691(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_666d5302b378e691"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95772795e9598b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_95772795E9598B69, GROUP_NAME, "count_python_9_95772795e9598b69")]
    #[bench::empty(args = (0usize), setup = setup_native_95772795e9598b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95772795e9598b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95772795e9598b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95772795e9598b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95772795e9598b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95772795e9598b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95772795e9598b69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95772795e9598b69)]
    #[bench::space_run(args = (8usize), setup = setup_native_95772795e9598b69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95772795e9598b69)]
    #[bench::alternating(args = (10usize), setup = setup_native_95772795e9598b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95772795e9598b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95772795e9598b69)]
    fn native_95772795e9598b69(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95772795e9598b69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95772795e9598b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_95772795E9598B69, GROUP_NAME, "count_rust_9_95772795e9598b69")]
    #[bench::empty(args = (0usize), setup = setup_rust_95772795e9598b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95772795e9598b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95772795e9598b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95772795e9598b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95772795e9598b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95772795e9598b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95772795e9598b69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95772795e9598b69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95772795e9598b69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95772795e9598b69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95772795e9598b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95772795e9598b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95772795e9598b69)]
    fn rust_95772795e9598b69(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95772795e9598b69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95772795e9598b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95772795E9598B69,
        GROUP_NAME,
        "count_rust_9_95772795e9598b69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95772795e9598b69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95772795e9598b69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95772795e9598b69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95772795e9598b69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95772795e9598b69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95772795e9598b69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95772795e9598b69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95772795e9598b69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95772795e9598b69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95772795e9598b69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95772795e9598b69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95772795e9598b69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95772795e9598b69)]
    fn reference_95772795e9598b69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95772795e9598b69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cc305a4d2fe3b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CC305A4D2FE3B8C,
        GROUP_NAME,
        "count_python_a_z_2_s_7cc305a4d2fe3b8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cc305a4d2fe3b8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cc305a4d2fe3b8c)]
    fn native_7cc305a4d2fe3b8c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cc305a4d2fe3b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cc305a4d2fe3b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CC305A4D2FE3B8C,
        GROUP_NAME,
        "count_rust_a_z_2_s_7cc305a4d2fe3b8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cc305a4d2fe3b8c)]
    fn rust_7cc305a4d2fe3b8c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cc305a4d2fe3b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cc305a4d2fe3b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CC305A4D2FE3B8C,
        GROUP_NAME,
        "count_rust_a_z_2_s_7cc305a4d2fe3b8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cc305a4d2fe3b8c)]
    fn reference_7cc305a4d2fe3b8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cc305a4d2fe3b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a68a246687df1c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A68A246687DF1C6E,
        GROUP_NAME,
        "count_python_0_9a_f_8_a68a246687df1c6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a68a246687df1c6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a68a246687df1c6e)]
    fn native_a68a246687df1c6e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a68a246687df1c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a68a246687df1c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A68A246687DF1C6E,
        GROUP_NAME,
        "count_rust_0_9a_f_8_a68a246687df1c6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a68a246687df1c6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a68a246687df1c6e)]
    fn rust_a68a246687df1c6e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a68a246687df1c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a68a246687df1c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A68A246687DF1C6E,
        GROUP_NAME,
        "count_rust_0_9a_f_8_a68a246687df1c6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a68a246687df1c6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a68a246687df1c6e)]
    fn reference_a68a246687df1c6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a68a246687df1c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0164bd7d2fd57c08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0164BD7D2FD57C08,
        GROUP_NAME,
        "count_python_bon_b_0164bd7d2fd57c08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::space_run(args = (8usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::alternating(args = (10usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0164bd7d2fd57c08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0164bd7d2fd57c08)]
    fn native_0164bd7d2fd57c08(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0164bd7d2fd57c08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0164bd7d2fd57c08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0164BD7D2FD57C08, GROUP_NAME, "count_rust_bon_b_0164bd7d2fd57c08")]
    #[bench::empty(args = (0usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0164bd7d2fd57c08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0164bd7d2fd57c08)]
    fn rust_0164bd7d2fd57c08(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0164bd7d2fd57c08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0164bd7d2fd57c08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0164BD7D2FD57C08,
        GROUP_NAME,
        "count_rust_bon_b_0164bd7d2fd57c08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0164bd7d2fd57c08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0164bd7d2fd57c08)]
    fn reference_0164bd7d2fd57c08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0164bd7d2fd57c08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc2cf7f63524d8ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC2CF7F63524D8AC,
        GROUP_NAME,
        "count_python_py_123_0_9_fc2cf7f63524d8ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc2cf7f63524d8ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc2cf7f63524d8ac)]
    fn native_fc2cf7f63524d8ac(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc2cf7f63524d8ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc2cf7f63524d8ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC2CF7F63524D8AC,
        GROUP_NAME,
        "count_rust_py_123_0_9_fc2cf7f63524d8ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc2cf7f63524d8ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc2cf7f63524d8ac)]
    fn rust_fc2cf7f63524d8ac(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc2cf7f63524d8ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc2cf7f63524d8ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC2CF7F63524D8AC,
        GROUP_NAME,
        "count_rust_py_123_0_9_fc2cf7f63524d8ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc2cf7f63524d8ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc2cf7f63524d8ac)]
    fn reference_fc2cf7f63524d8ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc2cf7f63524d8ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b154015aa4a38da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B154015AA4A38DA8,
        GROUP_NAME,
        "count_python_a_za_z0_9_b154015aa4a38da8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b154015aa4a38da8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b154015aa4a38da8)]
    fn native_b154015aa4a38da8(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b154015aa4a38da8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b154015aa4a38da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B154015AA4A38DA8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b154015aa4a38da8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b154015aa4a38da8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b154015aa4a38da8)]
    fn rust_b154015aa4a38da8(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b154015aa4a38da8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b154015aa4a38da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B154015AA4A38DA8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b154015aa4a38da8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b154015aa4a38da8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b154015aa4a38da8)]
    fn reference_b154015aa4a38da8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b154015aa4a38da8"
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
                criterion::BenchmarkId::new(NATIVE_059118DE9216ED94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_059118de9216ed94(regime);
                    bencher.iter(|| native_059118de9216ed94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_059118DE9216ED94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_059118de9216ed94(regime);
                    bencher.iter(|| rust_059118de9216ed94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_059118DE9216ED94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_059118de9216ed94(regime);
                    bencher.iter(|| reference_059118de9216ed94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA295E4367FAA783.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea295e4367faa783(regime);
                    bencher.iter(|| native_ea295e4367faa783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA295E4367FAA783.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea295e4367faa783(regime);
                    bencher.iter(|| rust_ea295e4367faa783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA295E4367FAA783.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea295e4367faa783(regime);
                    bencher.iter(|| reference_ea295e4367faa783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B30F935AB9FEF243.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b30f935ab9fef243(regime);
                    bencher.iter(|| rust_b30f935ab9fef243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B30F935AB9FEF243.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b30f935ab9fef243(regime);
                    bencher.iter(|| reference_b30f935ab9fef243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F168DD3A1891AF33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f168dd3a1891af33(regime);
                    bencher.iter(|| native_f168dd3a1891af33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F168DD3A1891AF33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f168dd3a1891af33(regime);
                    bencher.iter(|| rust_f168dd3a1891af33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F168DD3A1891AF33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f168dd3a1891af33(regime);
                    bencher.iter(|| reference_f168dd3a1891af33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_274909F44F1964FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_274909f44f1964fc(regime);
                    bencher.iter(|| native_274909f44f1964fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_274909F44F1964FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_274909f44f1964fc(regime);
                    bencher.iter(|| rust_274909f44f1964fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_274909F44F1964FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_274909f44f1964fc(regime);
                    bencher.iter(|| reference_274909f44f1964fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D68404A6534CB4F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d68404a6534cb4f7(regime);
                    bencher.iter(|| native_d68404a6534cb4f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D68404A6534CB4F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d68404a6534cb4f7(regime);
                    bencher.iter(|| rust_d68404a6534cb4f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D68404A6534CB4F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d68404a6534cb4f7(regime);
                    bencher.iter(|| reference_d68404a6534cb4f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18D7781CF3345D59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18d7781cf3345d59(regime);
                    bencher.iter(|| native_18d7781cf3345d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18D7781CF3345D59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18d7781cf3345d59(regime);
                    bencher.iter(|| rust_18d7781cf3345d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18D7781CF3345D59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18d7781cf3345d59(regime);
                    bencher.iter(|| reference_18d7781cf3345d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2242451B149FF14D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2242451b149ff14d(regime);
                    bencher.iter(|| native_2242451b149ff14d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2242451B149FF14D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2242451b149ff14d(regime);
                    bencher.iter(|| rust_2242451b149ff14d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2242451B149FF14D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2242451b149ff14d(regime);
                    bencher.iter(|| reference_2242451b149ff14d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6280FC0563E76554.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6280fc0563e76554(regime);
                    bencher.iter(|| native_6280fc0563e76554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6280FC0563E76554.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6280fc0563e76554(regime);
                    bencher.iter(|| rust_6280fc0563e76554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6280FC0563E76554.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6280fc0563e76554(regime);
                    bencher.iter(|| reference_6280fc0563e76554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F461F86D6F412201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f461f86d6f412201(regime);
                    bencher.iter(|| native_f461f86d6f412201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F461F86D6F412201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f461f86d6f412201(regime);
                    bencher.iter(|| rust_f461f86d6f412201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F461F86D6F412201.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f461f86d6f412201(regime);
                    bencher.iter(|| reference_f461f86d6f412201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16F811D7293A73B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16f811d7293a73b3(regime);
                    bencher.iter(|| rust_16f811d7293a73b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16F811D7293A73B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16f811d7293a73b3(regime);
                    bencher.iter(|| reference_16f811d7293a73b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1B3C201F3F543D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1b3c201f3f543d3(regime);
                    bencher.iter(|| rust_c1b3c201f3f543d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1B3C201F3F543D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1b3c201f3f543d3(regime);
                    bencher.iter(|| reference_c1b3c201f3f543d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA35DD1ECEA9FF41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea35dd1ecea9ff41(regime);
                    bencher.iter(|| native_ea35dd1ecea9ff41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA35DD1ECEA9FF41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea35dd1ecea9ff41(regime);
                    bencher.iter(|| rust_ea35dd1ecea9ff41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA35DD1ECEA9FF41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea35dd1ecea9ff41(regime);
                    bencher.iter(|| reference_ea35dd1ecea9ff41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C9B6C56CE7E9BE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c9b6c56ce7e9be0(regime);
                    bencher.iter(|| rust_3c9b6c56ce7e9be0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C9B6C56CE7E9BE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c9b6c56ce7e9be0(regime);
                    bencher.iter(|| reference_3c9b6c56ce7e9be0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_476661DC73F936A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_476661dc73f936a4(regime);
                    bencher.iter(|| native_476661dc73f936a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_476661DC73F936A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_476661dc73f936a4(regime);
                    bencher.iter(|| rust_476661dc73f936a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_476661DC73F936A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_476661dc73f936a4(regime);
                    bencher.iter(|| reference_476661dc73f936a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E99B975E56C376E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e99b975e56c376e(regime);
                    bencher.iter(|| native_8e99b975e56c376e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E99B975E56C376E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e99b975e56c376e(regime);
                    bencher.iter(|| rust_8e99b975e56c376e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E99B975E56C376E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e99b975e56c376e(regime);
                    bencher.iter(|| reference_8e99b975e56c376e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F832D5E829DBFC7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f832d5e829dbfc7f(regime);
                    bencher.iter(|| native_f832d5e829dbfc7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F832D5E829DBFC7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f832d5e829dbfc7f(regime);
                    bencher.iter(|| rust_f832d5e829dbfc7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F832D5E829DBFC7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f832d5e829dbfc7f(regime);
                    bencher.iter(|| reference_f832d5e829dbfc7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EFFC432ED2DC684.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6effc432ed2dc684(regime);
                    bencher.iter(|| native_6effc432ed2dc684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EFFC432ED2DC684.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6effc432ed2dc684(regime);
                    bencher.iter(|| rust_6effc432ed2dc684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EFFC432ED2DC684.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6effc432ed2dc684(regime);
                    bencher.iter(|| reference_6effc432ed2dc684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D276109216D26F1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d276109216d26f1d(regime);
                    bencher.iter(|| native_d276109216d26f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D276109216D26F1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d276109216d26f1d(regime);
                    bencher.iter(|| rust_d276109216d26f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D276109216D26F1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d276109216d26f1d(regime);
                    bencher.iter(|| reference_d276109216d26f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7632760ACFD1618.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7632760acfd1618(regime);
                    bencher.iter(|| native_d7632760acfd1618(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7632760ACFD1618.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7632760acfd1618(regime);
                    bencher.iter(|| rust_d7632760acfd1618(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7632760ACFD1618.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7632760acfd1618(regime);
                    bencher.iter(|| reference_d7632760acfd1618(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D5678F897CF729D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d5678f897cf729d(regime);
                    bencher.iter(|| native_2d5678f897cf729d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D5678F897CF729D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d5678f897cf729d(regime);
                    bencher.iter(|| rust_2d5678f897cf729d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D5678F897CF729D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d5678f897cf729d(regime);
                    bencher.iter(|| reference_2d5678f897cf729d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_829EC67FA258BBBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_829ec67fa258bbbc(regime);
                    bencher.iter(|| native_829ec67fa258bbbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_829EC67FA258BBBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_829ec67fa258bbbc(regime);
                    bencher.iter(|| rust_829ec67fa258bbbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_829EC67FA258BBBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_829ec67fa258bbbc(regime);
                    bencher.iter(|| reference_829ec67fa258bbbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_732E57EF16A1014E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_732e57ef16a1014e(regime);
                    bencher.iter(|| native_732e57ef16a1014e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_732E57EF16A1014E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_732e57ef16a1014e(regime);
                    bencher.iter(|| rust_732e57ef16a1014e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_732E57EF16A1014E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_732e57ef16a1014e(regime);
                    bencher.iter(|| reference_732e57ef16a1014e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D768E9B42628219.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d768e9b42628219(regime);
                    bencher.iter(|| native_7d768e9b42628219(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D768E9B42628219.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d768e9b42628219(regime);
                    bencher.iter(|| rust_7d768e9b42628219(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D768E9B42628219.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d768e9b42628219(regime);
                    bencher.iter(|| reference_7d768e9b42628219(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9880243CE29DDFDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9880243ce29ddfda(regime);
                    bencher.iter(|| native_9880243ce29ddfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9880243CE29DDFDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9880243ce29ddfda(regime);
                    bencher.iter(|| rust_9880243ce29ddfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9880243CE29DDFDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9880243ce29ddfda(regime);
                    bencher.iter(|| reference_9880243ce29ddfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_666D5302B378E691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_666d5302b378e691(regime);
                    bencher.iter(|| native_666d5302b378e691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_666D5302B378E691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_666d5302b378e691(regime);
                    bencher.iter(|| rust_666d5302b378e691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_666D5302B378E691.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_666d5302b378e691(regime);
                    bencher.iter(|| reference_666d5302b378e691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95772795E9598B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95772795e9598b69(regime);
                    bencher.iter(|| native_95772795e9598b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95772795E9598B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95772795e9598b69(regime);
                    bencher.iter(|| rust_95772795e9598b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95772795E9598B69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95772795e9598b69(regime);
                    bencher.iter(|| reference_95772795e9598b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CC305A4D2FE3B8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cc305a4d2fe3b8c(regime);
                    bencher.iter(|| native_7cc305a4d2fe3b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CC305A4D2FE3B8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cc305a4d2fe3b8c(regime);
                    bencher.iter(|| rust_7cc305a4d2fe3b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CC305A4D2FE3B8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cc305a4d2fe3b8c(regime);
                    bencher.iter(|| reference_7cc305a4d2fe3b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A68A246687DF1C6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a68a246687df1c6e(regime);
                    bencher.iter(|| native_a68a246687df1c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A68A246687DF1C6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a68a246687df1c6e(regime);
                    bencher.iter(|| rust_a68a246687df1c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A68A246687DF1C6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a68a246687df1c6e(regime);
                    bencher.iter(|| reference_a68a246687df1c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0164BD7D2FD57C08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0164bd7d2fd57c08(regime);
                    bencher.iter(|| native_0164bd7d2fd57c08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0164BD7D2FD57C08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0164bd7d2fd57c08(regime);
                    bencher.iter(|| rust_0164bd7d2fd57c08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0164BD7D2FD57C08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0164bd7d2fd57c08(regime);
                    bencher.iter(|| reference_0164bd7d2fd57c08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC2CF7F63524D8AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc2cf7f63524d8ac(regime);
                    bencher.iter(|| native_fc2cf7f63524d8ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC2CF7F63524D8AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc2cf7f63524d8ac(regime);
                    bencher.iter(|| rust_fc2cf7f63524d8ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC2CF7F63524D8AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc2cf7f63524d8ac(regime);
                    bencher.iter(|| reference_fc2cf7f63524d8ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B154015AA4A38DA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b154015aa4a38da8(regime);
                    bencher.iter(|| native_b154015aa4a38da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B154015AA4A38DA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b154015aa4a38da8(regime);
                    bencher.iter(|| rust_b154015aa4a38da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B154015AA4A38DA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b154015aa4a38da8(regime);
                    bencher.iter(|| reference_b154015aa4a38da8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_059118DE9216ED94 , RUST_059118DE9216ED94 , REFERENCE_059118DE9216ED94 , NATIVE_EA295E4367FAA783 , RUST_EA295E4367FAA783 , REFERENCE_EA295E4367FAA783 , RUST_B30F935AB9FEF243 , REFERENCE_B30F935AB9FEF243 , NATIVE_F168DD3A1891AF33 , RUST_F168DD3A1891AF33 , REFERENCE_F168DD3A1891AF33 , NATIVE_274909F44F1964FC , RUST_274909F44F1964FC , REFERENCE_274909F44F1964FC , NATIVE_D68404A6534CB4F7 , RUST_D68404A6534CB4F7 , REFERENCE_D68404A6534CB4F7 , NATIVE_18D7781CF3345D59 , RUST_18D7781CF3345D59 , REFERENCE_18D7781CF3345D59 , NATIVE_2242451B149FF14D , RUST_2242451B149FF14D , REFERENCE_2242451B149FF14D , NATIVE_6280FC0563E76554 , RUST_6280FC0563E76554 , REFERENCE_6280FC0563E76554 , NATIVE_F461F86D6F412201 , RUST_F461F86D6F412201 , REFERENCE_F461F86D6F412201 , RUST_16F811D7293A73B3 , REFERENCE_16F811D7293A73B3 , RUST_C1B3C201F3F543D3 , REFERENCE_C1B3C201F3F543D3 , NATIVE_EA35DD1ECEA9FF41 , RUST_EA35DD1ECEA9FF41 , REFERENCE_EA35DD1ECEA9FF41 , RUST_3C9B6C56CE7E9BE0 , REFERENCE_3C9B6C56CE7E9BE0 , NATIVE_476661DC73F936A4 , RUST_476661DC73F936A4 , REFERENCE_476661DC73F936A4 , NATIVE_8E99B975E56C376E , RUST_8E99B975E56C376E , REFERENCE_8E99B975E56C376E , NATIVE_F832D5E829DBFC7F , RUST_F832D5E829DBFC7F , REFERENCE_F832D5E829DBFC7F , NATIVE_6EFFC432ED2DC684 , RUST_6EFFC432ED2DC684 , REFERENCE_6EFFC432ED2DC684 , NATIVE_D276109216D26F1D , RUST_D276109216D26F1D , REFERENCE_D276109216D26F1D , NATIVE_D7632760ACFD1618 , RUST_D7632760ACFD1618 , REFERENCE_D7632760ACFD1618 , NATIVE_2D5678F897CF729D , RUST_2D5678F897CF729D , REFERENCE_2D5678F897CF729D , NATIVE_829EC67FA258BBBC , RUST_829EC67FA258BBBC , REFERENCE_829EC67FA258BBBC , NATIVE_732E57EF16A1014E , RUST_732E57EF16A1014E , REFERENCE_732E57EF16A1014E , NATIVE_7D768E9B42628219 , RUST_7D768E9B42628219 , REFERENCE_7D768E9B42628219 , NATIVE_9880243CE29DDFDA , RUST_9880243CE29DDFDA , REFERENCE_9880243CE29DDFDA , NATIVE_666D5302B378E691 , RUST_666D5302B378E691 , REFERENCE_666D5302B378E691 , NATIVE_95772795E9598B69 , RUST_95772795E9598B69 , REFERENCE_95772795E9598B69 , NATIVE_7CC305A4D2FE3B8C , RUST_7CC305A4D2FE3B8C , REFERENCE_7CC305A4D2FE3B8C , NATIVE_A68A246687DF1C6E , RUST_A68A246687DF1C6E , REFERENCE_A68A246687DF1C6E , NATIVE_0164BD7D2FD57C08 , RUST_0164BD7D2FD57C08 , REFERENCE_0164BD7D2FD57C08 , NATIVE_FC2CF7F63524D8AC , RUST_FC2CF7F63524D8AC , REFERENCE_FC2CF7F63524D8AC , NATIVE_B154015AA4A38DA8 , RUST_B154015AA4A38DA8 , REFERENCE_B154015AA4A38DA8] , } , } ,);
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
