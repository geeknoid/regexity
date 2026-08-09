//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_002";
regexity::regex!(Native0, "R[0-9]+\\(", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "R[0-9]+\\(", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\{[a-zA-Z#]+\\}", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\{[a-zA-Z#]+\\}", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "eyJ[A-Za-z0-9_-]{20,}\\.[A-Za-z0-9_-]{20,}\\.[A-Za-z0-9_-]{20,}",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "eyJ[A-Za-z0-9_-]{20,}\\.[A-Za-z0-9_-]{20,}\\.[A-Za-z0-9_-]{20,}",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "=[a-fA-F0-9]{2}", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "=[a-fA-F0-9]{2}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\\\[0-9]{3}", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\\\[0-9]{3}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "0x[a-fA-F0-9]{40}", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "0x[a-fA-F0-9]{40}", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "%[A-Fa-f0-9]{2}", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "%[A-Fa-f0-9]{2}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\x1b\\[[ -@]*[A-~]", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\x1b\\[[ -@]*[A-~]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\x1b\\[[0-9;?]*[A-Za-z]", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\x1b\\[[0-9;?]*[A-Za-z]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\x1b\\[[0-9;]*m", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\x1b\\[[0-9;]*m", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "visual_encoder*", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "visual_encoder*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\n[ ]* , [ ]*\n", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\n[ ]* , [ ]*\n", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "#( Netscape)? HTTP Cookie File", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "#( Netscape)? HTTP Cookie File", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "/auth/refresh/?", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "/auth/refresh/?", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "linux(?:2)?", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "linux(?:2)?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "/documents/upload/async/?", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "/documents/upload/async/?", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "/auth/login/?", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "/auth/login/?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "/auth/register/?", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "/auth/register/?", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "/auth/logout(?:-all)?/?", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "/auth/logout(?:-all)?/?", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "shr4?_?64\\.o", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "shr4?_?64\\.o", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\\\left\\(\\\\d?d?dot", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\\\left\\(\\\\d?d?dot", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "Authored by:? ", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "Authored by:? ", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "unsupported url scheme: \"wss?\"",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "unsupported url scheme: \"wss?\"", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[A-Za-z0-9_-]+", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[A-Za-z0-9_-]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[ \\t\\n\\r\\f\\v]+", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[ \\t\\n\\r\\f\\v]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[%\\(\\) \\$\\.\\[\\]:]+", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[%\\(\\) \\$\\.\\[\\]:]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[!#$%&'*+\\-.^_`|~0-9A-Za-z]+", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[!#$%&'*+\\-.^_`|~0-9A-Za-z]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[a-zA-Z0-9_]+", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[a-zA-Z0-9_]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[%\\(\\) \\$]+", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[%\\(\\) \\$]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[a-zA-Z0-9._-]+", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[a-zA-Z0-9._-]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "-+", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "-+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[0-9a-f]{40}", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[0-9a-f]{40}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14946usize,
        id: "2f95aa3453ccd6c0",
        pattern: "R[0-9]+\\(",
        engine: "Python re",
        url: "https://github.com/allenai/lumos/blob/146dd9d61bb295582e9e432980f60b9ff4ecfe5c/eval/gsm/utils.py#L95",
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
        index: 8493usize,
        id: "6f2f925b51c057a5",
        pattern: "\\{[a-zA-Z#]+\\}",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/endpoint_provider.py#L44",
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
        index: 15127usize,
        id: "2662b8fb906abd9f",
        pattern: "eyJ[A-Za-z0-9_-]{20,}\\.[A-Za-z0-9_-]{20,}\\.[A-Za-z0-9_-]{20,}",
        engine: "Python re",
        url: "https://github.com/tmu-k/finnkino-schedule/blob/f0c211e325154786b3afe543eb857bc00f61b155/generate.py#L27",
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
        index: 4498usize,
        id: "3a9e7c31c7498104",
        pattern: "=[a-fA-F0-9]{2}",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/quoprimime.py#L300",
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
        index: 7511usize,
        id: "4e43b2a95738abf8",
        pattern: "\\\\[0-9]{3}",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/linux.py#L81",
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
        index: 15215usize,
        id: "847530fb5498abd7",
        pattern: "0x[a-fA-F0-9]{40}",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L100",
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
        index: 396usize,
        id: "bb1dfba6ecbd16dc",
        pattern: "%[A-Fa-f0-9]{2}",
        engine: "Python re",
        url: "https://github.com/encode/httpx/blob/b5addb64f0161ff6bfe94c124ef76f6a1fba5254/httpx/_urlparse.py#L37",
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
        index: 8413usize,
        id: "dbcde954fbc72208",
        pattern: "\\x1b\\[[ -@]*[A-~]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_pyrepl/utils.py#L22",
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
        index: 15134usize,
        id: "e237f155ffb8350b",
        pattern: "\\x1b\\[[0-9;?]*[A-Za-z]",
        engine: "Python re",
        url: "https://github.com/HANLINGVABCN/xgent-telegram/blob/65198c8f72ddcadb4fe686718f5d88d7e3237d8e/xgent_app/cli_palette.py#L91",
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
        index: 8414usize,
        id: "850486d7c0a276db",
        pattern: "\\x1b\\[[0-9;]*m",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/sphinxext/ipython_directive.py#L223",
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
        index: 13893usize,
        id: "98fd259f687de4ac",
        pattern: "visual_encoder*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/blip/convert_blip_original_pytorch_to_hf.py#L57",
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
        index: 75usize,
        id: "ded2df055032c233",
        pattern: "\n[ ]* , [ ]*\n",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/hstore.py#L333",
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
        index: 312usize,
        id: "3be865ccd290491f",
        pattern: "#( Netscape)? HTTP Cookie File",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L56",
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
        index: 15405usize,
        id: "28cb3275a874be36",
        pattern: "/auth/refresh/?",
        engine: "Python re",
        url: "https://github.com/icey1287/SuperMew/blob/23f8f14970954d50ab5c3f7af97919935cccde4d/backend/rate_limits/policy.py#L89",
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
        index: 13521usize,
        id: "310386ffca22c498",
        pattern: "linux(?:2)?",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/platform/__init__.py#L19",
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
        index: 15409usize,
        id: "59ae65b8fe4c8889",
        pattern: "/documents/upload/async/?",
        engine: "Python re",
        url: "https://github.com/icey1287/SuperMew/blob/23f8f14970954d50ab5c3f7af97919935cccde4d/backend/rate_limits/policy.py#L109",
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
        index: 15403usize,
        id: "74253a57248a270c",
        pattern: "/auth/login/?",
        engine: "Python re",
        url: "https://github.com/icey1287/SuperMew/blob/23f8f14970954d50ab5c3f7af97919935cccde4d/backend/rate_limits/policy.py#L79",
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
        index: 15404usize,
        id: "cadc04464ce109f2",
        pattern: "/auth/register/?",
        engine: "Python re",
        url: "https://github.com/icey1287/SuperMew/blob/23f8f14970954d50ab5c3f7af97919935cccde4d/backend/rate_limits/policy.py#L84",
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
        index: 15406usize,
        id: "97dc2b070d7af804",
        pattern: "/auth/logout(?:-all)?/?",
        engine: "Python re",
        url: "https://github.com/icey1287/SuperMew/blob/23f8f14970954d50ab5c3f7af97919935cccde4d/backend/rate_limits/policy.py#L94",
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
        index: 13743usize,
        id: "147d384bd77743a4",
        pattern: "shr4?_?64\\.o",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/ctypes/_aix.py#L140",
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
        index: 7538usize,
        id: "ee0514a3d3055b9b",
        pattern: "\\\\left\\(\\\\d?d?dot",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/printing/latex.py#L731",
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
        index: 4648usize,
        id: "1b33919a40b31a6d",
        pattern: "Authored by:? ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_changelog.py#L245",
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
        index: 13842usize,
        id: "fa8c8d641239e722",
        pattern: "unsupported url scheme: \"wss?\"",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L4322",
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
        index: 15559usize,
        id: "0077965179c939f4",
        pattern: "[A-Za-z0-9_-]+",
        engine: "Python re",
        url: "https://github.com/agentscope-ai/QwenPaw/blob/1a4f4d8a9c29753002172c044a166b04136bd37f/src/qwenpaw/drivers/handlers/mcp.py#L407",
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
        index: 5300usize,
        id: "5bdb9ea3e486448a",
        pattern: "[ \\t\\n\\r\\f\\v]+",
        engine: "Python re",
        url: "https://github.com/mkdocs/mkdocs/blob/2862536793b3c67d9d83c33e0dd6d50a791928f8/mkdocs/contrib/search/search_index.py#L51",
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
        index: 5355usize,
        id: "5eb382c7125511c4",
        pattern: "[%\\(\\) \\$\\.\\[\\]:]+",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/elements.py#L5982",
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
        index: 5319usize,
        id: "6fef461746062a23",
        pattern: "[!#$%&'*+\\-.^_`|~0-9A-Za-z]+",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L434",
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
        index: 6168usize,
        id: "9e9a2e33a24f7111",
        pattern: "[a-zA-Z0-9_]+",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/search/zh.py#L45",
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
        index: 5356usize,
        id: "f0c6d4d159a46e2e",
        pattern: "[%\\(\\) \\$]+",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/elements.py#L5976",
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
        index: 15280usize,
        id: "f4b5120aa9a5bc8e",
        pattern: "[a-zA-Z0-9._-]+",
        engine: "Python re",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/products/warehouse_sources/backend/temporal/data_imports/sources/devin_ai/devin_ai.py#L37",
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
        index: 15458usize,
        id: "07d01507b497e229",
        pattern: "-+",
        engine: "Python re",
        url: "https://github.com/HafizMMoaz/corvos/blob/ed125c5db47ac0caf4d31f2ae6d12a33c4fcfe42/backend/app/automations/templating/filters.py#L21",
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
        index: 15284usize,
        id: "1ff869539ef0f2db",
        pattern: "[0-9a-f]{40}",
        engine: "Python re",
        url: "https://github.com/ShaftHQ/SHAFT_ENGINE/blob/e7d329bd3b28c69af8f9b4d63aef9bf99bb9a1fb/chaos-engine/bootstrap.py#L32",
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
    fn setup_rust_2f95aa3453ccd6c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2F95AA3453CCD6C0, GROUP_NAME, "count_rust_r_0_9_2f95aa3453ccd6c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f95aa3453ccd6c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f95aa3453ccd6c0)]
    fn rust_2f95aa3453ccd6c0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f95aa3453ccd6c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f95aa3453ccd6c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F95AA3453CCD6C0,
        GROUP_NAME,
        "count_rust_r_0_9_2f95aa3453ccd6c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f95aa3453ccd6c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f95aa3453ccd6c0)]
    fn reference_2f95aa3453ccd6c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f95aa3453ccd6c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f2f925b51c057a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F2F925B51C057A5,
        GROUP_NAME,
        "count_rust_a_za_z_6f2f925b51c057a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f2f925b51c057a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f2f925b51c057a5)]
    fn rust_6f2f925b51c057a5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f2f925b51c057a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f2f925b51c057a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F2F925B51C057A5,
        GROUP_NAME,
        "count_rust_a_za_z_6f2f925b51c057a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f2f925b51c057a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f2f925b51c057a5)]
    fn reference_6f2f925b51c057a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f2f925b51c057a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2662b8fb906abd9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2662B8FB906ABD9F,
        GROUP_NAME,
        "count_rust_eyj_a_za_z0_2662b8fb906abd9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2662b8fb906abd9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2662b8fb906abd9f)]
    fn rust_2662b8fb906abd9f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2662b8fb906abd9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2662b8fb906abd9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2662B8FB906ABD9F,
        GROUP_NAME,
        "count_rust_eyj_a_za_z0_2662b8fb906abd9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2662b8fb906abd9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2662b8fb906abd9f)]
    fn reference_2662b8fb906abd9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2662b8fb906abd9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a9e7c31c7498104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A9E7C31C7498104,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_3a9e7c31c7498104"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a9e7c31c7498104)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a9e7c31c7498104)]
    fn rust_3a9e7c31c7498104(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a9e7c31c7498104"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a9e7c31c7498104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A9E7C31C7498104,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_3a9e7c31c7498104"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a9e7c31c7498104)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a9e7c31c7498104)]
    fn reference_3a9e7c31c7498104(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a9e7c31c7498104"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e43b2a95738abf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4E43B2A95738ABF8, GROUP_NAME, "count_rust_0_9_3_4e43b2a95738abf8")]
    #[bench::empty(args = (0usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e43b2a95738abf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e43b2a95738abf8)]
    fn rust_4e43b2a95738abf8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e43b2a95738abf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e43b2a95738abf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E43B2A95738ABF8,
        GROUP_NAME,
        "count_rust_0_9_3_4e43b2a95738abf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e43b2a95738abf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e43b2a95738abf8)]
    fn reference_4e43b2a95738abf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e43b2a95738abf8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_847530fb5498abd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_847530FB5498ABD7,
        GROUP_NAME,
        "count_rust_0x_a_fa_f0_847530fb5498abd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_847530fb5498abd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_847530fb5498abd7)]
    fn rust_847530fb5498abd7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_847530fb5498abd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_847530fb5498abd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_847530FB5498ABD7,
        GROUP_NAME,
        "count_rust_0x_a_fa_f0_847530fb5498abd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_847530fb5498abd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_847530fb5498abd7)]
    fn reference_847530fb5498abd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_847530fb5498abd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb1dfba6ecbd16dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB1DFBA6ECBD16DC,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_bb1dfba6ecbd16dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb1dfba6ecbd16dc)]
    fn rust_bb1dfba6ecbd16dc(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb1dfba6ecbd16dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb1dfba6ecbd16dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB1DFBA6ECBD16DC,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_bb1dfba6ecbd16dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb1dfba6ecbd16dc)]
    fn reference_bb1dfba6ecbd16dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb1dfba6ecbd16dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbcde954fbc72208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DBCDE954FBC72208, GROUP_NAME, "count_rust_x1b_a_dbcde954fbc72208")]
    #[bench::empty(args = (0usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbcde954fbc72208)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbcde954fbc72208)]
    fn rust_dbcde954fbc72208(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbcde954fbc72208"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbcde954fbc72208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBCDE954FBC72208,
        GROUP_NAME,
        "count_rust_x1b_a_dbcde954fbc72208"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbcde954fbc72208)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbcde954fbc72208)]
    fn reference_dbcde954fbc72208(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbcde954fbc72208"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e237f155ffb8350b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E237F155FFB8350B,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_e237f155ffb8350b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e237f155ffb8350b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e237f155ffb8350b)]
    fn rust_e237f155ffb8350b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e237f155ffb8350b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e237f155ffb8350b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E237F155FFB8350B,
        GROUP_NAME,
        "count_rust_x1b_0_9_a_e237f155ffb8350b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e237f155ffb8350b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e237f155ffb8350b)]
    fn reference_e237f155ffb8350b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e237f155ffb8350b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_850486d7c0a276db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_850486D7C0A276DB,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_850486d7c0a276db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_850486d7c0a276db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_850486d7c0a276db)]
    fn rust_850486d7c0a276db(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_850486d7c0a276db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_850486d7c0a276db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_850486D7C0A276DB,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_850486d7c0a276db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_850486d7c0a276db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_850486d7c0a276db)]
    fn reference_850486d7c0a276db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_850486d7c0a276db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98fd259f687de4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98FD259F687DE4AC,
        GROUP_NAME,
        "count_rust_visual_encoder_98fd259f687de4ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98fd259f687de4ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98fd259f687de4ac)]
    fn rust_98fd259f687de4ac(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98fd259f687de4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98fd259f687de4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98FD259F687DE4AC,
        GROUP_NAME,
        "count_rust_visual_encoder_98fd259f687de4ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98fd259f687de4ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98fd259f687de4ac)]
    fn reference_98fd259f687de4ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98fd259f687de4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ded2df055032c233(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DED2DF055032C233,
        GROUP_NAME,
        "count_rust_pattern_ded2df055032c233"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ded2df055032c233)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ded2df055032c233)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ded2df055032c233)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ded2df055032c233)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ded2df055032c233)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ded2df055032c233)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ded2df055032c233)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ded2df055032c233)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ded2df055032c233)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ded2df055032c233)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ded2df055032c233)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ded2df055032c233)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ded2df055032c233)]
    fn rust_ded2df055032c233(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ded2df055032c233"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ded2df055032c233(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DED2DF055032C233,
        GROUP_NAME,
        "count_rust_pattern_ded2df055032c233"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ded2df055032c233)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ded2df055032c233)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ded2df055032c233)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ded2df055032c233)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ded2df055032c233)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ded2df055032c233)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ded2df055032c233)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ded2df055032c233)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ded2df055032c233)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ded2df055032c233)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ded2df055032c233)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ded2df055032c233)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ded2df055032c233)]
    fn reference_ded2df055032c233(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ded2df055032c233"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3be865ccd290491f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BE865CCD290491F,
        GROUP_NAME,
        "count_rust_netscape_http_cookie_file_3be865ccd290491f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3be865ccd290491f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3be865ccd290491f)]
    fn rust_3be865ccd290491f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3be865ccd290491f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3be865ccd290491f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BE865CCD290491F,
        GROUP_NAME,
        "count_rust_netscape_http_cookie_file_3be865ccd290491f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3be865ccd290491f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3be865ccd290491f)]
    fn reference_3be865ccd290491f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3be865ccd290491f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28cb3275a874be36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28CB3275A874BE36,
        GROUP_NAME,
        "count_rust_auth_refresh_28cb3275a874be36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28cb3275a874be36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28cb3275a874be36)]
    fn rust_28cb3275a874be36(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28cb3275a874be36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28cb3275a874be36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28CB3275A874BE36,
        GROUP_NAME,
        "count_rust_auth_refresh_28cb3275a874be36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28cb3275a874be36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28cb3275a874be36)]
    fn reference_28cb3275a874be36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28cb3275a874be36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_310386ffca22c498(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_310386FFCA22C498,
        GROUP_NAME,
        "count_rust_linux_2_310386ffca22c498"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_310386ffca22c498)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_310386ffca22c498)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_310386ffca22c498)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_310386ffca22c498)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_310386ffca22c498)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_310386ffca22c498)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_310386ffca22c498)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_310386ffca22c498)]
    #[bench::space_run(args = (8usize), setup = setup_rust_310386ffca22c498)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_310386ffca22c498)]
    #[bench::alternating(args = (10usize), setup = setup_rust_310386ffca22c498)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_310386ffca22c498)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_310386ffca22c498)]
    fn rust_310386ffca22c498(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_310386ffca22c498"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_310386ffca22c498(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_310386FFCA22C498,
        GROUP_NAME,
        "count_rust_linux_2_310386ffca22c498"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_310386ffca22c498)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_310386ffca22c498)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_310386ffca22c498)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_310386ffca22c498)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_310386ffca22c498)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_310386ffca22c498)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_310386ffca22c498)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_310386ffca22c498)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_310386ffca22c498)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_310386ffca22c498)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_310386ffca22c498)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_310386ffca22c498)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_310386ffca22c498)]
    fn reference_310386ffca22c498(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_310386ffca22c498"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59ae65b8fe4c8889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59AE65B8FE4C8889,
        GROUP_NAME,
        "count_rust_documents_upload_async_59ae65b8fe4c8889"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59ae65b8fe4c8889)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59ae65b8fe4c8889)]
    fn rust_59ae65b8fe4c8889(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59ae65b8fe4c8889"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59ae65b8fe4c8889(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59AE65B8FE4C8889,
        GROUP_NAME,
        "count_rust_documents_upload_async_59ae65b8fe4c8889"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59ae65b8fe4c8889)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59ae65b8fe4c8889)]
    fn reference_59ae65b8fe4c8889(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59ae65b8fe4c8889"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74253a57248a270c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74253A57248A270C,
        GROUP_NAME,
        "count_rust_auth_login_74253a57248a270c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74253a57248a270c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74253a57248a270c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74253a57248a270c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74253a57248a270c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74253a57248a270c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74253a57248a270c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74253a57248a270c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74253a57248a270c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74253a57248a270c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74253a57248a270c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74253a57248a270c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74253a57248a270c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74253a57248a270c)]
    fn rust_74253a57248a270c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74253a57248a270c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74253a57248a270c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74253A57248A270C,
        GROUP_NAME,
        "count_rust_auth_login_74253a57248a270c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74253a57248a270c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74253a57248a270c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74253a57248a270c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74253a57248a270c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74253a57248a270c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74253a57248a270c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74253a57248a270c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74253a57248a270c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74253a57248a270c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74253a57248a270c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74253a57248a270c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74253a57248a270c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74253a57248a270c)]
    fn reference_74253a57248a270c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74253a57248a270c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cadc04464ce109f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CADC04464CE109F2,
        GROUP_NAME,
        "count_rust_auth_register_cadc04464ce109f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cadc04464ce109f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cadc04464ce109f2)]
    fn rust_cadc04464ce109f2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cadc04464ce109f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cadc04464ce109f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CADC04464CE109F2,
        GROUP_NAME,
        "count_rust_auth_register_cadc04464ce109f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cadc04464ce109f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cadc04464ce109f2)]
    fn reference_cadc04464ce109f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cadc04464ce109f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97dc2b070d7af804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97DC2B070D7AF804,
        GROUP_NAME,
        "count_rust_auth_logout_all_97dc2b070d7af804"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97dc2b070d7af804)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97dc2b070d7af804)]
    fn rust_97dc2b070d7af804(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97dc2b070d7af804"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97dc2b070d7af804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97DC2B070D7AF804,
        GROUP_NAME,
        "count_rust_auth_logout_all_97dc2b070d7af804"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97dc2b070d7af804)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97dc2b070d7af804)]
    fn reference_97dc2b070d7af804(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97dc2b070d7af804"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_147d384bd77743a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_147D384BD77743A4,
        GROUP_NAME,
        "count_rust_shr4_64_o_147d384bd77743a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_147d384bd77743a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_147d384bd77743a4)]
    fn rust_147d384bd77743a4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_147d384bd77743a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_147d384bd77743a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_147D384BD77743A4,
        GROUP_NAME,
        "count_rust_shr4_64_o_147d384bd77743a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_147d384bd77743a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_147d384bd77743a4)]
    fn reference_147d384bd77743a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_147d384bd77743a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee0514a3d3055b9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE0514A3D3055B9B,
        GROUP_NAME,
        "count_rust_left_d_d_dot_ee0514a3d3055b9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee0514a3d3055b9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee0514a3d3055b9b)]
    fn rust_ee0514a3d3055b9b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee0514a3d3055b9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee0514a3d3055b9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE0514A3D3055B9B,
        GROUP_NAME,
        "count_rust_left_d_d_dot_ee0514a3d3055b9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee0514a3d3055b9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee0514a3d3055b9b)]
    fn reference_ee0514a3d3055b9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee0514a3d3055b9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b33919a40b31a6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B33919A40B31A6D,
        GROUP_NAME,
        "count_rust_authored_by_1b33919a40b31a6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b33919a40b31a6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b33919a40b31a6d)]
    fn rust_1b33919a40b31a6d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b33919a40b31a6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b33919a40b31a6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B33919A40B31A6D,
        GROUP_NAME,
        "count_rust_authored_by_1b33919a40b31a6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b33919a40b31a6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b33919a40b31a6d)]
    fn reference_1b33919a40b31a6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b33919a40b31a6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa8c8d641239e722(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA8C8D641239E722,
        GROUP_NAME,
        "count_rust_unsupported_url_scheme_wss_fa8c8d641239e722"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa8c8d641239e722)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa8c8d641239e722)]
    fn rust_fa8c8d641239e722(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa8c8d641239e722"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa8c8d641239e722(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA8C8D641239E722,
        GROUP_NAME,
        "count_rust_unsupported_url_scheme_wss_fa8c8d641239e722"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa8c8d641239e722)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa8c8d641239e722)]
    fn reference_fa8c8d641239e722(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa8c8d641239e722"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0077965179c939f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0077965179C939F4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0077965179c939f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0077965179c939f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0077965179c939f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0077965179c939f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0077965179c939f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0077965179c939f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0077965179c939f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0077965179c939f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0077965179c939f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0077965179c939f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0077965179c939f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0077965179c939f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0077965179c939f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0077965179c939f4)]
    fn rust_0077965179c939f4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0077965179c939f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0077965179c939f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0077965179C939F4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0077965179c939f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0077965179c939f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0077965179c939f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0077965179c939f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0077965179c939f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0077965179c939f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0077965179c939f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0077965179c939f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0077965179c939f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0077965179c939f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0077965179c939f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0077965179c939f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0077965179c939f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0077965179c939f4)]
    fn reference_0077965179c939f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0077965179c939f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bdb9ea3e486448a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BDB9EA3E486448A,
        GROUP_NAME,
        "count_rust_t_n_r_f_5bdb9ea3e486448a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bdb9ea3e486448a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bdb9ea3e486448a)]
    fn rust_5bdb9ea3e486448a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bdb9ea3e486448a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bdb9ea3e486448a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BDB9EA3E486448A,
        GROUP_NAME,
        "count_rust_t_n_r_f_5bdb9ea3e486448a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bdb9ea3e486448a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bdb9ea3e486448a)]
    fn reference_5bdb9ea3e486448a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bdb9ea3e486448a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb382c7125511c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EB382C7125511C4,
        GROUP_NAME,
        "count_rust_pattern_5eb382c7125511c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb382c7125511c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb382c7125511c4)]
    fn rust_5eb382c7125511c4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb382c7125511c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb382c7125511c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB382C7125511C4,
        GROUP_NAME,
        "count_rust_pattern_5eb382c7125511c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb382c7125511c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb382c7125511c4)]
    fn reference_5eb382c7125511c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb382c7125511c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fef461746062a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FEF461746062A23,
        GROUP_NAME,
        "count_rust_0_9a_za_z_6fef461746062a23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fef461746062a23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fef461746062a23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fef461746062a23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fef461746062a23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fef461746062a23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fef461746062a23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fef461746062a23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fef461746062a23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fef461746062a23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fef461746062a23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fef461746062a23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fef461746062a23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fef461746062a23)]
    fn rust_6fef461746062a23(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fef461746062a23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fef461746062a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FEF461746062A23,
        GROUP_NAME,
        "count_rust_0_9a_za_z_6fef461746062a23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fef461746062a23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fef461746062a23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fef461746062a23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fef461746062a23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fef461746062a23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fef461746062a23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fef461746062a23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fef461746062a23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fef461746062a23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fef461746062a23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fef461746062a23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fef461746062a23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fef461746062a23)]
    fn reference_6fef461746062a23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fef461746062a23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e9a2e33a24f7111(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E9A2E33A24F7111,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9e9a2e33a24f7111"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e9a2e33a24f7111)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e9a2e33a24f7111)]
    fn rust_9e9a2e33a24f7111(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e9a2e33a24f7111"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e9a2e33a24f7111(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E9A2E33A24F7111,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9e9a2e33a24f7111"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e9a2e33a24f7111)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e9a2e33a24f7111)]
    fn reference_9e9a2e33a24f7111(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e9a2e33a24f7111"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0c6d4d159a46e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0C6D4D159A46E2E,
        GROUP_NAME,
        "count_rust_pattern_f0c6d4d159a46e2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0c6d4d159a46e2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0c6d4d159a46e2e)]
    fn rust_f0c6d4d159a46e2e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0c6d4d159a46e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0c6d4d159a46e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0C6D4D159A46E2E,
        GROUP_NAME,
        "count_rust_pattern_f0c6d4d159a46e2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0c6d4d159a46e2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0c6d4d159a46e2e)]
    fn reference_f0c6d4d159a46e2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0c6d4d159a46e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4b5120aa9a5bc8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4B5120AA9A5BC8E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f4b5120aa9a5bc8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4b5120aa9a5bc8e)]
    fn rust_f4b5120aa9a5bc8e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4b5120aa9a5bc8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4b5120aa9a5bc8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4B5120AA9A5BC8E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f4b5120aa9a5bc8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4b5120aa9a5bc8e)]
    fn reference_f4b5120aa9a5bc8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4b5120aa9a5bc8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07d01507b497e229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07D01507B497E229,
        GROUP_NAME,
        "count_rust_pattern_07d01507b497e229"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07d01507b497e229)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07d01507b497e229)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07d01507b497e229)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07d01507b497e229)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07d01507b497e229)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07d01507b497e229)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07d01507b497e229)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07d01507b497e229)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07d01507b497e229)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07d01507b497e229)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07d01507b497e229)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07d01507b497e229)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07d01507b497e229)]
    fn rust_07d01507b497e229(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07d01507b497e229"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07d01507b497e229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07D01507B497E229,
        GROUP_NAME,
        "count_rust_pattern_07d01507b497e229"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07d01507b497e229)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07d01507b497e229)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07d01507b497e229)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07d01507b497e229)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07d01507b497e229)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07d01507b497e229)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07d01507b497e229)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07d01507b497e229)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07d01507b497e229)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07d01507b497e229)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07d01507b497e229)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07d01507b497e229)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07d01507b497e229)]
    fn reference_07d01507b497e229(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07d01507b497e229"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ff869539ef0f2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FF869539EF0F2DB,
        GROUP_NAME,
        "count_rust_0_9a_f_40_1ff869539ef0f2db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ff869539ef0f2db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ff869539ef0f2db)]
    fn rust_1ff869539ef0f2db(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ff869539ef0f2db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ff869539ef0f2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FF869539EF0F2DB,
        GROUP_NAME,
        "count_rust_0_9a_f_40_1ff869539ef0f2db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ff869539ef0f2db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ff869539ef0f2db)]
    fn reference_1ff869539ef0f2db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ff869539ef0f2db"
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
                criterion::BenchmarkId::new(RUST_2F95AA3453CCD6C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f95aa3453ccd6c0(regime);
                    bencher.iter(|| rust_2f95aa3453ccd6c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F95AA3453CCD6C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f95aa3453ccd6c0(regime);
                    bencher.iter(|| reference_2f95aa3453ccd6c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F2F925B51C057A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f2f925b51c057a5(regime);
                    bencher.iter(|| rust_6f2f925b51c057a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F2F925B51C057A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f2f925b51c057a5(regime);
                    bencher.iter(|| reference_6f2f925b51c057a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2662B8FB906ABD9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2662b8fb906abd9f(regime);
                    bencher.iter(|| rust_2662b8fb906abd9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2662B8FB906ABD9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2662b8fb906abd9f(regime);
                    bencher.iter(|| reference_2662b8fb906abd9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A9E7C31C7498104.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a9e7c31c7498104(regime);
                    bencher.iter(|| rust_3a9e7c31c7498104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A9E7C31C7498104.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a9e7c31c7498104(regime);
                    bencher.iter(|| reference_3a9e7c31c7498104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E43B2A95738ABF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e43b2a95738abf8(regime);
                    bencher.iter(|| rust_4e43b2a95738abf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E43B2A95738ABF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e43b2a95738abf8(regime);
                    bencher.iter(|| reference_4e43b2a95738abf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_847530FB5498ABD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_847530fb5498abd7(regime);
                    bencher.iter(|| rust_847530fb5498abd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_847530FB5498ABD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_847530fb5498abd7(regime);
                    bencher.iter(|| reference_847530fb5498abd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB1DFBA6ECBD16DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb1dfba6ecbd16dc(regime);
                    bencher.iter(|| rust_bb1dfba6ecbd16dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB1DFBA6ECBD16DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb1dfba6ecbd16dc(regime);
                    bencher.iter(|| reference_bb1dfba6ecbd16dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBCDE954FBC72208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbcde954fbc72208(regime);
                    bencher.iter(|| rust_dbcde954fbc72208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBCDE954FBC72208.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbcde954fbc72208(regime);
                    bencher.iter(|| reference_dbcde954fbc72208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E237F155FFB8350B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e237f155ffb8350b(regime);
                    bencher.iter(|| rust_e237f155ffb8350b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E237F155FFB8350B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e237f155ffb8350b(regime);
                    bencher.iter(|| reference_e237f155ffb8350b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_850486D7C0A276DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_850486d7c0a276db(regime);
                    bencher.iter(|| rust_850486d7c0a276db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_850486D7C0A276DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_850486d7c0a276db(regime);
                    bencher.iter(|| reference_850486d7c0a276db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98FD259F687DE4AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98fd259f687de4ac(regime);
                    bencher.iter(|| rust_98fd259f687de4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98FD259F687DE4AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98fd259f687de4ac(regime);
                    bencher.iter(|| reference_98fd259f687de4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DED2DF055032C233.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ded2df055032c233(regime);
                    bencher.iter(|| rust_ded2df055032c233(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DED2DF055032C233.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ded2df055032c233(regime);
                    bencher.iter(|| reference_ded2df055032c233(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BE865CCD290491F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3be865ccd290491f(regime);
                    bencher.iter(|| rust_3be865ccd290491f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BE865CCD290491F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3be865ccd290491f(regime);
                    bencher.iter(|| reference_3be865ccd290491f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28CB3275A874BE36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28cb3275a874be36(regime);
                    bencher.iter(|| rust_28cb3275a874be36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28CB3275A874BE36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28cb3275a874be36(regime);
                    bencher.iter(|| reference_28cb3275a874be36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_310386FFCA22C498.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_310386ffca22c498(regime);
                    bencher.iter(|| rust_310386ffca22c498(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_310386FFCA22C498.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_310386ffca22c498(regime);
                    bencher.iter(|| reference_310386ffca22c498(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59AE65B8FE4C8889.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59ae65b8fe4c8889(regime);
                    bencher.iter(|| rust_59ae65b8fe4c8889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59AE65B8FE4C8889.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59ae65b8fe4c8889(regime);
                    bencher.iter(|| reference_59ae65b8fe4c8889(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74253A57248A270C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74253a57248a270c(regime);
                    bencher.iter(|| rust_74253a57248a270c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74253A57248A270C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74253a57248a270c(regime);
                    bencher.iter(|| reference_74253a57248a270c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CADC04464CE109F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cadc04464ce109f2(regime);
                    bencher.iter(|| rust_cadc04464ce109f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CADC04464CE109F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cadc04464ce109f2(regime);
                    bencher.iter(|| reference_cadc04464ce109f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97DC2B070D7AF804.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97dc2b070d7af804(regime);
                    bencher.iter(|| rust_97dc2b070d7af804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97DC2B070D7AF804.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97dc2b070d7af804(regime);
                    bencher.iter(|| reference_97dc2b070d7af804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_147D384BD77743A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_147d384bd77743a4(regime);
                    bencher.iter(|| rust_147d384bd77743a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_147D384BD77743A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_147d384bd77743a4(regime);
                    bencher.iter(|| reference_147d384bd77743a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE0514A3D3055B9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee0514a3d3055b9b(regime);
                    bencher.iter(|| rust_ee0514a3d3055b9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE0514A3D3055B9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee0514a3d3055b9b(regime);
                    bencher.iter(|| reference_ee0514a3d3055b9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B33919A40B31A6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b33919a40b31a6d(regime);
                    bencher.iter(|| rust_1b33919a40b31a6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B33919A40B31A6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b33919a40b31a6d(regime);
                    bencher.iter(|| reference_1b33919a40b31a6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA8C8D641239E722.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa8c8d641239e722(regime);
                    bencher.iter(|| rust_fa8c8d641239e722(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA8C8D641239E722.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa8c8d641239e722(regime);
                    bencher.iter(|| reference_fa8c8d641239e722(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0077965179C939F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0077965179c939f4(regime);
                    bencher.iter(|| rust_0077965179c939f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0077965179C939F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0077965179c939f4(regime);
                    bencher.iter(|| reference_0077965179c939f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BDB9EA3E486448A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bdb9ea3e486448a(regime);
                    bencher.iter(|| rust_5bdb9ea3e486448a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BDB9EA3E486448A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bdb9ea3e486448a(regime);
                    bencher.iter(|| reference_5bdb9ea3e486448a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB382C7125511C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb382c7125511c4(regime);
                    bencher.iter(|| rust_5eb382c7125511c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB382C7125511C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb382c7125511c4(regime);
                    bencher.iter(|| reference_5eb382c7125511c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FEF461746062A23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fef461746062a23(regime);
                    bencher.iter(|| rust_6fef461746062a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FEF461746062A23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fef461746062a23(regime);
                    bencher.iter(|| reference_6fef461746062a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E9A2E33A24F7111.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e9a2e33a24f7111(regime);
                    bencher.iter(|| rust_9e9a2e33a24f7111(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E9A2E33A24F7111.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e9a2e33a24f7111(regime);
                    bencher.iter(|| reference_9e9a2e33a24f7111(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0C6D4D159A46E2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0c6d4d159a46e2e(regime);
                    bencher.iter(|| rust_f0c6d4d159a46e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0C6D4D159A46E2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0c6d4d159a46e2e(regime);
                    bencher.iter(|| reference_f0c6d4d159a46e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4B5120AA9A5BC8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4b5120aa9a5bc8e(regime);
                    bencher.iter(|| rust_f4b5120aa9a5bc8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4B5120AA9A5BC8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4b5120aa9a5bc8e(regime);
                    bencher.iter(|| reference_f4b5120aa9a5bc8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07D01507B497E229.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07d01507b497e229(regime);
                    bencher.iter(|| rust_07d01507b497e229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07D01507B497E229.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07d01507b497e229(regime);
                    bencher.iter(|| reference_07d01507b497e229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FF869539EF0F2DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ff869539ef0f2db(regime);
                    bencher.iter(|| rust_1ff869539ef0f2db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FF869539EF0F2DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ff869539ef0f2db(regime);
                    bencher.iter(|| reference_1ff869539ef0f2db(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_2F95AA3453CCD6C0 , REFERENCE_2F95AA3453CCD6C0 , RUST_6F2F925B51C057A5 , REFERENCE_6F2F925B51C057A5 , RUST_2662B8FB906ABD9F , REFERENCE_2662B8FB906ABD9F , RUST_3A9E7C31C7498104 , REFERENCE_3A9E7C31C7498104 , RUST_4E43B2A95738ABF8 , REFERENCE_4E43B2A95738ABF8 , RUST_847530FB5498ABD7 , REFERENCE_847530FB5498ABD7 , RUST_BB1DFBA6ECBD16DC , REFERENCE_BB1DFBA6ECBD16DC , RUST_DBCDE954FBC72208 , REFERENCE_DBCDE954FBC72208 , RUST_E237F155FFB8350B , REFERENCE_E237F155FFB8350B , RUST_850486D7C0A276DB , REFERENCE_850486D7C0A276DB , RUST_98FD259F687DE4AC , REFERENCE_98FD259F687DE4AC , RUST_DED2DF055032C233 , REFERENCE_DED2DF055032C233 , RUST_3BE865CCD290491F , REFERENCE_3BE865CCD290491F , RUST_28CB3275A874BE36 , REFERENCE_28CB3275A874BE36 , RUST_310386FFCA22C498 , REFERENCE_310386FFCA22C498 , RUST_59AE65B8FE4C8889 , REFERENCE_59AE65B8FE4C8889 , RUST_74253A57248A270C , REFERENCE_74253A57248A270C , RUST_CADC04464CE109F2 , REFERENCE_CADC04464CE109F2 , RUST_97DC2B070D7AF804 , REFERENCE_97DC2B070D7AF804 , RUST_147D384BD77743A4 , REFERENCE_147D384BD77743A4 , RUST_EE0514A3D3055B9B , REFERENCE_EE0514A3D3055B9B , RUST_1B33919A40B31A6D , REFERENCE_1B33919A40B31A6D , RUST_FA8C8D641239E722 , REFERENCE_FA8C8D641239E722 , RUST_0077965179C939F4 , REFERENCE_0077965179C939F4 , RUST_5BDB9EA3E486448A , REFERENCE_5BDB9EA3E486448A , RUST_5EB382C7125511C4 , REFERENCE_5EB382C7125511C4 , RUST_6FEF461746062A23 , REFERENCE_6FEF461746062A23 , RUST_9E9A2E33A24F7111 , REFERENCE_9E9A2E33A24F7111 , RUST_F0C6D4D159A46E2E , REFERENCE_F0C6D4D159A46E2E , RUST_F4B5120AA9A5BC8E , REFERENCE_F4B5120AA9A5BC8E , RUST_07D01507B497E229 , REFERENCE_07D01507B497E229 , RUST_1FF869539EF0F2DB , REFERENCE_1FF869539EF0F2DB] , } , } ,);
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
