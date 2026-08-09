//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_008";
regexity::regex!(Native0, "\\w+$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\w+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, ".+ \\((CVSS:.+)\\)$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, ".+ \\((CVSS:.+)\\)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[ \\t]*#\\s*doctest:.+$", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[ \\t]*#\\s*doctest:.+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\s*(?P<bind>\\b[a-z]+\\w*\\b)\\s*=.*",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\s*(?P<bind>\\b[a-z]+\\w*\\b)\\s*=.*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\s*(?P<result>\\b[a-z]+\\w*\\b)\\s*=.*",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\s*(?P<result>\\b[a-z]+\\w*\\b)\\s*=.*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, ".*\\b111214\\b", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, ".*\\b111214\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\s*[x×]\\s?\\d+\\s*$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\s*[x×]\\s?\\d+\\s*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(.git)?$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(.git)?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(pinfo )?(\\?*)(.*?)(\\??$)", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(pinfo )?(\\?*)(.*?)(\\??$)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(private )?(public )?(static )?(override )? ?([a-zA-Z0-9_<>]+) ([a-zA-Z0-9_]+)(\\(.*?\\))$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(private )?(public )?(static )?(override )? ?([a-zA-Z0-9_<>]+) ([a-zA-Z0-9_]+)(\\(.*?\\))$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[^\\d](\\d+)$", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[^\\d](\\d+)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^\\W\\d]([\\w.]*) *$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^\\W\\d]([\\w.]*) *$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "..+?. IS NOT NULL$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "..+?. IS NOT NULL$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\d.\\d.\\d+$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\d.\\d.\\d+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\n     (\\$|\\*)\\s*function\\b",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\n     (\\$|\\*)\\s*function\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "derived: (.+?) \\((.+?)\\)$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "derived: (.+?) \\((.+?)\\)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\.\\. (.+?)::(.*)$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\.\\. (.+?)::(.*)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "s(\\d+)_p(\\d+)$", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "s(\\d+)_p(\\d+)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "_(?P<width>\\d+)x(?P<height>\\d+)\\.mp4$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "_(?P<width>\\d+)x(?P<height>\\d+)\\.mp4$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[([\\w\\d,-_]+)\\]$", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[([\\w\\d,-_]+)\\]$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "blk\\.(?P<bid>\\d+)\\.ffn_gate_up_projs\\.weight$",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "blk\\.(?P<bid>\\d+)\\.ffn_gate_up_projs\\.weight$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\[([\\w\\d,-_ ]+)\\]$", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\[([\\w\\d,-_ ]+)\\]$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "<ipython\\-input\\-(\\d+)-[a-z\\d]+>$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "<ipython\\-input\\-(\\d+)-[a-z\\d]+>$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "has_(\\w*)_function$", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "has_(\\w*)_function$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\((.*)\\)$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\((.*)\\)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\n    ([\\w!#$%&*+\\-.^`|~]*)'  # charset part, could be empty\n    [\\w!#$%&*+\\-.^`|~]*'  # don't care about language part, usually empty\n    ([\\w!#$%&'*+\\-.^`|~]+)$  # one or more token chars with percent encoding\n    ",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\n    ([\\w!#$%&*+\\-.^`|~]*)'  # charset part, could be empty\n    [\\w!#$%&*+\\-.^`|~]*'  # don't care about language part, usually empty\n    ([\\w!#$%&'*+\\-.^`|~]+)$  # one or more token chars with percent encoding\n    ",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "<a\\b([^>]*)>(.*?)</a>", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "<a\\b([^>]*)>(.*?)</a>", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "<a\\b([^>]*)>", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "<a\\b([^>]*)>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "<bitmovin-stream\\b[^>]*\\bstream-id=[\"\\'](?P<id>\\w+)",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "<bitmovin-stream\\b[^>]*\\bstream-id=[\"\\'](?P<id>\\w+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "NPY_NO_EXPORT\\s+(.*)$", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "NPY_NO_EXPORT\\s+(.*)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "-\\d+$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "-\\d+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\?versionId=[^\\s]+$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\?versionId=[^\\s]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15523usize,
        id: "8998123d7553df1b",
        pattern: "\\w+$",
        engine: "Python re",
        url: "https://github.com/analyticsbyted/tweetClassification/blob/02f21a1699a44b0392af69650b38f88ad6af8e69/myenv/Lib/site-packages/IPython/core/completer.py#L2443",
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
        index: 15006usize,
        id: "2a121aad3aef2e1e",
        pattern: ".+ \\((CVSS:.+)\\)$",
        engine: "Python re",
        url: "https://github.com/1modm/petereport/blob/d66df450a62964272fe425573629d685acbdf788/app/preport/models.py#L11",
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
        index: 5306usize,
        id: "8d426d8fc6a2c52c",
        pattern: "[ \\t]*#\\s*doctest:.+$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/doctest.py#L42",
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
        index: 8190usize,
        id: "580a27237710e43d",
        pattern: "\\s*(?P<bind>\\b[a-z]+\\w*\\b)\\s*=.*",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L694",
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
        index: 8195usize,
        id: "5d80a5270ebdb54f",
        pattern: "\\s*(?P<result>\\b[a-z]+\\w*\\b)\\s*=.*",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L693",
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
        index: 3501usize,
        id: "22e76a638fef45cd",
        pattern: ".*\\b111214\\b",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/base.py#L3245",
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
        index: 15147usize,
        id: "e8613a985ee1a802",
        pattern: "\\s*[x×]\\s?\\d+\\s*$",
        engine: "Python re",
        url: "https://github.com/Electerior/g2bmaster-AI/blob/3afb0c60555512aeeafb0fb7a231175f08072bb3/bidpipe/.agents/scripts/migrate_price_db.py#L23",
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
        index: 732usize,
        id: "0eb0747514e4b12b",
        pattern: "(.git)?$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/vcs/git/backend.py#L242",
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
        index: 3168usize,
        id: "36d220669216981e",
        pattern: "(pinfo )?(\\?*)(.*?)(\\??$)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magics/namespace.py#L52",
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
        index: 14987usize,
        id: "9bc6a4053780ad93",
        pattern: "(private )?(public )?(static )?(override )? ?([a-zA-Z0-9_<>]+) ([a-zA-Z0-9_]+)(\\(.*?\\))$",
        engine: "Python re",
        url: "https://github.com/CombatExtended-Continued/CombatExtended/blob/aeac06d7a45d0f367b80f1b0e4eff298bb919835/Reference.py#L22",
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
        index: 5983usize,
        id: "843ebbf23b7aab6b",
        pattern: "[^\\d](\\d+)$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bloom/convert_bloom_original_checkpoint_to_pytorch.py#L72",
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
        index: 5972usize,
        id: "d6eb53bda9a77552",
        pattern: "[^\\W\\d]([\\w.]*) *$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/prefilter.py#L39",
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
        index: 3554usize,
        id: "f593763a52e0dbe7",
        pattern: "..+?. IS NOT NULL$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/oracle/base.py#L3797",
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
        index: 8042usize,
        id: "f109530001b1f05a",
        pattern: "\\d.\\d.\\d+$",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/scripts/prepare-release-pr.py#L150",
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
        index: 8058usize,
        id: "866e453391213425",
        pattern: "\\n     (\\$|\\*)\\s*function\\b",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L53",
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
        index: 13207usize,
        id: "88067897386ac98d",
        pattern: "derived: (.+?) \\((.+?)\\)$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/puzzle/provider.py#L909",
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
        index: 6697usize,
        id: "f5366d8c067dabe3",
        pattern: "\\.\\. (.+?)::(.*)$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/rst.py#L33",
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
        index: 13716usize,
        id: "b71e6afd80576159",
        pattern: "s(\\d+)_p(\\d+)$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abematv.py#L350",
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
        index: 12978usize,
        id: "345916534755b9c6",
        pattern: "_(?P<width>\\d+)x(?P<height>\\d+)\\.mp4$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/ard.py#L105",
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
        index: 7344usize,
        id: "1b346b4d01461434",
        pattern: "\\[([\\w\\d,-_]+)\\]$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/dependency_specification.py#L199",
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
        index: 13109usize,
        id: "7cf62b09ee6b0049",
        pattern: "blk\\.(?P<bid>\\d+)\\.ffn_gate_up_projs\\.weight$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L186",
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
        index: 7343usize,
        id: "fca270b061cac8cc",
        pattern: "\\[([\\w\\d,-_ ]+)\\]$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/dependency_specification.py#L80",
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
        index: 4406usize,
        id: "cd2c8ce00e8fe40c",
        pattern: "<ipython\\-input\\-(\\d+)-[a-z\\d]+>$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magics/code.py#L54",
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
        index: 13348usize,
        id: "bf8f17c3d72365e3",
        pattern: "has_(\\w*)_function$",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/contrib/gis/db/backends/base/features.py#L99",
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
        index: 6371usize,
        id: "ce054d4744d94f1f",
        pattern: "\\((.*)\\)$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/roles.py#L464",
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
        index: 46usize,
        id: "20d86307471b5497",
        pattern: "\n    ([\\w!#$%&*+\\-.^`|~]*)'  # charset part, could be empty\n    [\\w!#$%&*+\\-.^`|~]*'  # don't care about language part, usually empty\n    ([\\w!#$%&'*+\\-.^`|~]+)$  # one or more token chars with percent encoding\n    ",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/http.py#L543",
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
        index: 4359usize,
        id: "6206670ee5042109",
        pattern: "<a\\b([^>]*)>(.*?)</a>",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L24",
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
        index: 4358usize,
        id: "d91e3334f45d1a01",
        pattern: "<a\\b([^>]*)>",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L25",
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
        index: 4370usize,
        id: "7a173fb4ad01a28f",
        pattern: "<bitmovin-stream\\b[^>]*\\bstream-id=[\"\\'](?P<id>\\w+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bitmovin.py#L54",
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
        index: 5003usize,
        id: "580119fe63c3fa50",
        pattern: "NPY_NO_EXPORT\\s+(.*)$",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_core/code_generators/genapi.py#L275",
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
        index: 15142usize,
        id: "106cbf79875e32b7",
        pattern: "-\\d+$",
        engine: "Python re",
        url: "https://github.com/gabrielgsbier/odoo-source-mirror/blob/847cd7e10874caa587478686c0210fc92d780ad9/addons/mrp/models/mrp_production.py#L1957",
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
        index: 6939usize,
        id: "468746f6198b37b0",
        pattern: "\\?versionId=[^\\s]+$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/handlers.py#L105",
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
    fn setup_native_8998123d7553df1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8998123D7553DF1B, GROUP_NAME, "count_python_w_8998123d7553df1b")]
    #[bench::empty(args = (0usize), setup = setup_native_8998123d7553df1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8998123d7553df1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8998123d7553df1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8998123d7553df1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8998123d7553df1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8998123d7553df1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8998123d7553df1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8998123d7553df1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8998123d7553df1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8998123d7553df1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8998123d7553df1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8998123d7553df1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8998123d7553df1b)]
    fn native_8998123d7553df1b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8998123d7553df1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8998123d7553df1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8998123D7553DF1B, GROUP_NAME, "count_rust_w_8998123d7553df1b")]
    #[bench::empty(args = (0usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8998123d7553df1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8998123d7553df1b)]
    fn rust_8998123d7553df1b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8998123d7553df1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8998123d7553df1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8998123D7553DF1B,
        GROUP_NAME,
        "count_rust_w_8998123d7553df1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8998123d7553df1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8998123d7553df1b)]
    fn reference_8998123d7553df1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8998123d7553df1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a121aad3aef2e1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A121AAD3AEF2E1E,
        GROUP_NAME,
        "count_python_cvss_2a121aad3aef2e1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a121aad3aef2e1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a121aad3aef2e1e)]
    fn native_2a121aad3aef2e1e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a121aad3aef2e1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a121aad3aef2e1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A121AAD3AEF2E1E, GROUP_NAME, "count_rust_cvss_2a121aad3aef2e1e")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a121aad3aef2e1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a121aad3aef2e1e)]
    fn rust_2a121aad3aef2e1e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a121aad3aef2e1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a121aad3aef2e1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A121AAD3AEF2E1E,
        GROUP_NAME,
        "count_rust_cvss_2a121aad3aef2e1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a121aad3aef2e1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a121aad3aef2e1e)]
    fn reference_2a121aad3aef2e1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a121aad3aef2e1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d426d8fc6a2c52c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D426D8FC6A2C52C,
        GROUP_NAME,
        "count_python_t_s_doctest_8d426d8fc6a2c52c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d426d8fc6a2c52c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d426d8fc6a2c52c)]
    fn native_8d426d8fc6a2c52c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d426d8fc6a2c52c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d426d8fc6a2c52c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D426D8FC6A2C52C,
        GROUP_NAME,
        "count_rust_t_s_doctest_8d426d8fc6a2c52c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d426d8fc6a2c52c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d426d8fc6a2c52c)]
    fn rust_8d426d8fc6a2c52c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d426d8fc6a2c52c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d426d8fc6a2c52c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D426D8FC6A2C52C,
        GROUP_NAME,
        "count_rust_t_s_doctest_8d426d8fc6a2c52c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d426d8fc6a2c52c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d426d8fc6a2c52c)]
    fn reference_8d426d8fc6a2c52c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d426d8fc6a2c52c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_580a27237710e43d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_580A27237710E43D,
        GROUP_NAME,
        "count_python_s_p_bind_b_580a27237710e43d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_580a27237710e43d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_580a27237710e43d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_580a27237710e43d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_580a27237710e43d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_580a27237710e43d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_580a27237710e43d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_580a27237710e43d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_580a27237710e43d)]
    #[bench::space_run(args = (8usize), setup = setup_native_580a27237710e43d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_580a27237710e43d)]
    #[bench::alternating(args = (10usize), setup = setup_native_580a27237710e43d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_580a27237710e43d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_580a27237710e43d)]
    fn native_580a27237710e43d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_580a27237710e43d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_580a27237710e43d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_580A27237710E43D,
        GROUP_NAME,
        "count_rust_s_p_bind_b_580a27237710e43d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_580a27237710e43d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_580a27237710e43d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_580a27237710e43d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_580a27237710e43d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_580a27237710e43d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_580a27237710e43d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_580a27237710e43d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_580a27237710e43d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_580a27237710e43d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_580a27237710e43d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_580a27237710e43d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_580a27237710e43d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_580a27237710e43d)]
    fn rust_580a27237710e43d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_580a27237710e43d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_580a27237710e43d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_580A27237710E43D,
        GROUP_NAME,
        "count_rust_s_p_bind_b_580a27237710e43d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_580a27237710e43d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_580a27237710e43d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_580a27237710e43d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_580a27237710e43d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_580a27237710e43d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_580a27237710e43d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_580a27237710e43d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_580a27237710e43d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_580a27237710e43d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_580a27237710e43d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_580a27237710e43d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_580a27237710e43d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_580a27237710e43d)]
    fn reference_580a27237710e43d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_580a27237710e43d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d80a5270ebdb54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D80A5270EBDB54F,
        GROUP_NAME,
        "count_python_s_p_result_b_5d80a5270ebdb54f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d80a5270ebdb54f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d80a5270ebdb54f)]
    fn native_5d80a5270ebdb54f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d80a5270ebdb54f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d80a5270ebdb54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D80A5270EBDB54F,
        GROUP_NAME,
        "count_rust_s_p_result_b_5d80a5270ebdb54f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d80a5270ebdb54f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d80a5270ebdb54f)]
    fn rust_5d80a5270ebdb54f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d80a5270ebdb54f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d80a5270ebdb54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D80A5270EBDB54F,
        GROUP_NAME,
        "count_rust_s_p_result_b_5d80a5270ebdb54f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d80a5270ebdb54f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d80a5270ebdb54f)]
    fn reference_5d80a5270ebdb54f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d80a5270ebdb54f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22e76a638fef45cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22E76A638FEF45CD,
        GROUP_NAME,
        "count_python_b111214_b_22e76a638fef45cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22e76a638fef45cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22e76a638fef45cd)]
    fn native_22e76a638fef45cd(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22e76a638fef45cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22e76a638fef45cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22E76A638FEF45CD,
        GROUP_NAME,
        "count_rust_b111214_b_22e76a638fef45cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22e76a638fef45cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22e76a638fef45cd)]
    fn rust_22e76a638fef45cd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22e76a638fef45cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22e76a638fef45cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22E76A638FEF45CD,
        GROUP_NAME,
        "count_rust_b111214_b_22e76a638fef45cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22e76a638fef45cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22e76a638fef45cd)]
    fn reference_22e76a638fef45cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22e76a638fef45cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8613a985ee1a802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8613A985EE1A802,
        GROUP_NAME,
        "count_python_s_x_s_d_e8613a985ee1a802"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8613a985ee1a802)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8613a985ee1a802)]
    fn native_e8613a985ee1a802(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8613a985ee1a802"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8613a985ee1a802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8613A985EE1A802,
        GROUP_NAME,
        "count_rust_s_x_s_d_e8613a985ee1a802"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8613a985ee1a802)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8613a985ee1a802)]
    fn rust_e8613a985ee1a802(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8613a985ee1a802"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8613a985ee1a802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8613A985EE1A802,
        GROUP_NAME,
        "count_rust_s_x_s_d_e8613a985ee1a802"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8613a985ee1a802)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8613a985ee1a802)]
    fn reference_e8613a985ee1a802(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8613a985ee1a802"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0eb0747514e4b12b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EB0747514E4B12B,
        GROUP_NAME,
        "count_python_git_0eb0747514e4b12b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0eb0747514e4b12b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0eb0747514e4b12b)]
    fn native_0eb0747514e4b12b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0eb0747514e4b12b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eb0747514e4b12b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0EB0747514E4B12B, GROUP_NAME, "count_rust_git_0eb0747514e4b12b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eb0747514e4b12b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eb0747514e4b12b)]
    fn rust_0eb0747514e4b12b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eb0747514e4b12b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eb0747514e4b12b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EB0747514E4B12B,
        GROUP_NAME,
        "count_rust_git_0eb0747514e4b12b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eb0747514e4b12b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eb0747514e4b12b)]
    fn reference_0eb0747514e4b12b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eb0747514e4b12b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36d220669216981e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36D220669216981E,
        GROUP_NAME,
        "count_python_pinfo_36d220669216981e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36d220669216981e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36d220669216981e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36d220669216981e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36d220669216981e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36d220669216981e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36d220669216981e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36d220669216981e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36d220669216981e)]
    #[bench::space_run(args = (8usize), setup = setup_native_36d220669216981e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36d220669216981e)]
    #[bench::alternating(args = (10usize), setup = setup_native_36d220669216981e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36d220669216981e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36d220669216981e)]
    fn native_36d220669216981e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36d220669216981e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36d220669216981e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_36D220669216981E, GROUP_NAME, "count_rust_pinfo_36d220669216981e")]
    #[bench::empty(args = (0usize), setup = setup_rust_36d220669216981e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36d220669216981e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36d220669216981e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36d220669216981e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36d220669216981e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36d220669216981e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36d220669216981e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36d220669216981e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36d220669216981e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36d220669216981e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36d220669216981e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36d220669216981e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36d220669216981e)]
    fn rust_36d220669216981e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36d220669216981e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36d220669216981e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36D220669216981E,
        GROUP_NAME,
        "count_rust_pinfo_36d220669216981e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36d220669216981e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36d220669216981e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36d220669216981e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36d220669216981e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36d220669216981e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36d220669216981e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36d220669216981e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36d220669216981e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36d220669216981e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36d220669216981e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36d220669216981e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36d220669216981e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36d220669216981e)]
    fn reference_36d220669216981e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36d220669216981e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bc6a4053780ad93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BC6A4053780AD93,
        GROUP_NAME,
        "count_python_private_public_static_overri_9bc6a4053780ad93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bc6a4053780ad93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bc6a4053780ad93)]
    fn native_9bc6a4053780ad93(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bc6a4053780ad93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bc6a4053780ad93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BC6A4053780AD93,
        GROUP_NAME,
        "count_rust_private_public_static_overri_9bc6a4053780ad93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bc6a4053780ad93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bc6a4053780ad93)]
    fn rust_9bc6a4053780ad93(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bc6a4053780ad93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bc6a4053780ad93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BC6A4053780AD93,
        GROUP_NAME,
        "count_rust_private_public_static_overri_9bc6a4053780ad93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bc6a4053780ad93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bc6a4053780ad93)]
    fn reference_9bc6a4053780ad93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bc6a4053780ad93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_843ebbf23b7aab6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_843EBBF23B7AAB6B,
        GROUP_NAME,
        "count_python_d_d_843ebbf23b7aab6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_843ebbf23b7aab6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_843ebbf23b7aab6b)]
    fn native_843ebbf23b7aab6b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_843ebbf23b7aab6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_843ebbf23b7aab6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_843EBBF23B7AAB6B, GROUP_NAME, "count_rust_d_d_843ebbf23b7aab6b")]
    #[bench::empty(args = (0usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_843ebbf23b7aab6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_843ebbf23b7aab6b)]
    fn rust_843ebbf23b7aab6b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_843ebbf23b7aab6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_843ebbf23b7aab6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_843EBBF23B7AAB6B,
        GROUP_NAME,
        "count_rust_d_d_843ebbf23b7aab6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_843ebbf23b7aab6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_843ebbf23b7aab6b)]
    fn reference_843ebbf23b7aab6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_843ebbf23b7aab6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6eb53bda9a77552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6EB53BDA9A77552,
        GROUP_NAME,
        "count_python_w_d_w_d6eb53bda9a77552"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6eb53bda9a77552)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6eb53bda9a77552)]
    fn native_d6eb53bda9a77552(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6eb53bda9a77552"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6eb53bda9a77552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D6EB53BDA9A77552, GROUP_NAME, "count_rust_w_d_w_d6eb53bda9a77552")]
    #[bench::empty(args = (0usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6eb53bda9a77552)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6eb53bda9a77552)]
    fn rust_d6eb53bda9a77552(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6eb53bda9a77552"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6eb53bda9a77552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6EB53BDA9A77552,
        GROUP_NAME,
        "count_rust_w_d_w_d6eb53bda9a77552"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6eb53bda9a77552)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6eb53bda9a77552)]
    fn reference_d6eb53bda9a77552(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6eb53bda9a77552"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f593763a52e0dbe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F593763A52E0DBE7,
        GROUP_NAME,
        "count_python_is_not_null_f593763a52e0dbe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f593763a52e0dbe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f593763a52e0dbe7)]
    fn native_f593763a52e0dbe7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f593763a52e0dbe7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f593763a52e0dbe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F593763A52E0DBE7,
        GROUP_NAME,
        "count_rust_is_not_null_f593763a52e0dbe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f593763a52e0dbe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f593763a52e0dbe7)]
    fn rust_f593763a52e0dbe7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f593763a52e0dbe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f593763a52e0dbe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F593763A52E0DBE7,
        GROUP_NAME,
        "count_rust_is_not_null_f593763a52e0dbe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f593763a52e0dbe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f593763a52e0dbe7)]
    fn reference_f593763a52e0dbe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f593763a52e0dbe7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f109530001b1f05a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F109530001B1F05A,
        GROUP_NAME,
        "count_python_d_d_d_f109530001b1f05a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f109530001b1f05a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f109530001b1f05a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f109530001b1f05a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f109530001b1f05a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f109530001b1f05a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f109530001b1f05a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f109530001b1f05a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f109530001b1f05a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f109530001b1f05a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f109530001b1f05a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f109530001b1f05a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f109530001b1f05a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f109530001b1f05a)]
    fn native_f109530001b1f05a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f109530001b1f05a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f109530001b1f05a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F109530001B1F05A, GROUP_NAME, "count_rust_d_d_d_f109530001b1f05a")]
    #[bench::empty(args = (0usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f109530001b1f05a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f109530001b1f05a)]
    fn rust_f109530001b1f05a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f109530001b1f05a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f109530001b1f05a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F109530001B1F05A,
        GROUP_NAME,
        "count_rust_d_d_d_f109530001b1f05a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f109530001b1f05a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f109530001b1f05a)]
    fn reference_f109530001b1f05a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f109530001b1f05a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_866e453391213425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_866E453391213425,
        GROUP_NAME,
        "count_python_n_s_function_b_866e453391213425"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_866e453391213425)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_866e453391213425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_866e453391213425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_866e453391213425)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_866e453391213425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_866e453391213425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_866e453391213425)]
    #[bench::zero_run(args = (7usize), setup = setup_native_866e453391213425)]
    #[bench::space_run(args = (8usize), setup = setup_native_866e453391213425)]
    #[bench::newline_run(args = (9usize), setup = setup_native_866e453391213425)]
    #[bench::alternating(args = (10usize), setup = setup_native_866e453391213425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_866e453391213425)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_866e453391213425)]
    fn native_866e453391213425(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_866e453391213425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_866e453391213425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_866E453391213425,
        GROUP_NAME,
        "count_rust_n_s_function_b_866e453391213425"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_866e453391213425)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_866e453391213425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_866e453391213425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_866e453391213425)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_866e453391213425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_866e453391213425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_866e453391213425)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_866e453391213425)]
    #[bench::space_run(args = (8usize), setup = setup_rust_866e453391213425)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_866e453391213425)]
    #[bench::alternating(args = (10usize), setup = setup_rust_866e453391213425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_866e453391213425)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_866e453391213425)]
    fn rust_866e453391213425(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_866e453391213425"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_866e453391213425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_866E453391213425,
        GROUP_NAME,
        "count_rust_n_s_function_b_866e453391213425"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_866e453391213425)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_866e453391213425)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_866e453391213425)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_866e453391213425)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_866e453391213425)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_866e453391213425)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_866e453391213425)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_866e453391213425)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_866e453391213425)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_866e453391213425)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_866e453391213425)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_866e453391213425)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_866e453391213425)]
    fn reference_866e453391213425(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_866e453391213425"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88067897386ac98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88067897386AC98D,
        GROUP_NAME,
        "count_python_derived_88067897386ac98d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88067897386ac98d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88067897386ac98d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88067897386ac98d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88067897386ac98d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88067897386ac98d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88067897386ac98d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88067897386ac98d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88067897386ac98d)]
    #[bench::space_run(args = (8usize), setup = setup_native_88067897386ac98d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88067897386ac98d)]
    #[bench::alternating(args = (10usize), setup = setup_native_88067897386ac98d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88067897386ac98d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88067897386ac98d)]
    fn native_88067897386ac98d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88067897386ac98d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88067897386ac98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88067897386AC98D,
        GROUP_NAME,
        "count_rust_derived_88067897386ac98d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88067897386ac98d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88067897386ac98d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88067897386ac98d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88067897386ac98d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88067897386ac98d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88067897386ac98d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88067897386ac98d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88067897386ac98d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88067897386ac98d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88067897386ac98d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88067897386ac98d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88067897386ac98d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88067897386ac98d)]
    fn rust_88067897386ac98d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88067897386ac98d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88067897386ac98d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88067897386AC98D,
        GROUP_NAME,
        "count_rust_derived_88067897386ac98d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88067897386ac98d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88067897386ac98d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88067897386ac98d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88067897386ac98d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88067897386ac98d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88067897386ac98d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88067897386ac98d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88067897386ac98d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88067897386ac98d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88067897386ac98d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88067897386ac98d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88067897386ac98d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88067897386ac98d)]
    fn reference_88067897386ac98d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88067897386ac98d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5366d8c067dabe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5366D8C067DABE3,
        GROUP_NAME,
        "count_python_pattern_f5366d8c067dabe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5366d8c067dabe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5366d8c067dabe3)]
    fn native_f5366d8c067dabe3(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5366d8c067dabe3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5366d8c067dabe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5366D8C067DABE3,
        GROUP_NAME,
        "count_rust_pattern_f5366d8c067dabe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5366d8c067dabe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5366d8c067dabe3)]
    fn rust_f5366d8c067dabe3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5366d8c067dabe3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5366d8c067dabe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5366D8C067DABE3,
        GROUP_NAME,
        "count_rust_pattern_f5366d8c067dabe3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5366d8c067dabe3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5366d8c067dabe3)]
    fn reference_f5366d8c067dabe3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5366d8c067dabe3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b71e6afd80576159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B71E6AFD80576159,
        GROUP_NAME,
        "count_python_s_d_p_d_b71e6afd80576159"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b71e6afd80576159)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b71e6afd80576159)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b71e6afd80576159)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b71e6afd80576159)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b71e6afd80576159)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b71e6afd80576159)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b71e6afd80576159)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b71e6afd80576159)]
    #[bench::space_run(args = (8usize), setup = setup_native_b71e6afd80576159)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b71e6afd80576159)]
    #[bench::alternating(args = (10usize), setup = setup_native_b71e6afd80576159)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b71e6afd80576159)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b71e6afd80576159)]
    fn native_b71e6afd80576159(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b71e6afd80576159"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b71e6afd80576159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B71E6AFD80576159,
        GROUP_NAME,
        "count_rust_s_d_p_d_b71e6afd80576159"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b71e6afd80576159)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b71e6afd80576159)]
    fn rust_b71e6afd80576159(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b71e6afd80576159"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b71e6afd80576159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B71E6AFD80576159,
        GROUP_NAME,
        "count_rust_s_d_p_d_b71e6afd80576159"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b71e6afd80576159)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b71e6afd80576159)]
    fn reference_b71e6afd80576159(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b71e6afd80576159"
        );
        std::hint::black_box(result)
    }
    fn setup_native_345916534755b9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_345916534755B9C6,
        GROUP_NAME,
        "count_python_p_width_d_x_345916534755b9c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_345916534755b9c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_345916534755b9c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_345916534755b9c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_345916534755b9c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_345916534755b9c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_345916534755b9c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_345916534755b9c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_345916534755b9c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_345916534755b9c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_345916534755b9c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_345916534755b9c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_345916534755b9c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_345916534755b9c6)]
    fn native_345916534755b9c6(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_345916534755b9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_345916534755b9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_345916534755B9C6,
        GROUP_NAME,
        "count_rust_p_width_d_x_345916534755b9c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_345916534755b9c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_345916534755b9c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_345916534755b9c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_345916534755b9c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_345916534755b9c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_345916534755b9c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_345916534755b9c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_345916534755b9c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_345916534755b9c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_345916534755b9c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_345916534755b9c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_345916534755b9c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_345916534755b9c6)]
    fn rust_345916534755b9c6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_345916534755b9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_345916534755b9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_345916534755B9C6,
        GROUP_NAME,
        "count_rust_p_width_d_x_345916534755b9c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_345916534755b9c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_345916534755b9c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_345916534755b9c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_345916534755b9c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_345916534755b9c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_345916534755b9c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_345916534755b9c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_345916534755b9c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_345916534755b9c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_345916534755b9c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_345916534755b9c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_345916534755b9c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_345916534755b9c6)]
    fn reference_345916534755b9c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_345916534755b9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b346b4d01461434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B346B4D01461434,
        GROUP_NAME,
        "count_python_w_d_1b346b4d01461434"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b346b4d01461434)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b346b4d01461434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b346b4d01461434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b346b4d01461434)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b346b4d01461434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b346b4d01461434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b346b4d01461434)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b346b4d01461434)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b346b4d01461434)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b346b4d01461434)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b346b4d01461434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b346b4d01461434)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b346b4d01461434)]
    fn native_1b346b4d01461434(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b346b4d01461434"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b346b4d01461434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B346B4D01461434, GROUP_NAME, "count_rust_w_d_1b346b4d01461434")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b346b4d01461434)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b346b4d01461434)]
    fn rust_1b346b4d01461434(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b346b4d01461434"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b346b4d01461434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B346B4D01461434,
        GROUP_NAME,
        "count_rust_w_d_1b346b4d01461434"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b346b4d01461434)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b346b4d01461434)]
    fn reference_1b346b4d01461434(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b346b4d01461434"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cf62b09ee6b0049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CF62B09EE6B0049,
        GROUP_NAME,
        "count_python_blk_p_bid_d_7cf62b09ee6b0049"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cf62b09ee6b0049)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cf62b09ee6b0049)]
    fn native_7cf62b09ee6b0049(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cf62b09ee6b0049"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cf62b09ee6b0049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CF62B09EE6B0049,
        GROUP_NAME,
        "count_rust_blk_p_bid_d_7cf62b09ee6b0049"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cf62b09ee6b0049)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cf62b09ee6b0049)]
    fn rust_7cf62b09ee6b0049(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cf62b09ee6b0049"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cf62b09ee6b0049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CF62B09EE6B0049,
        GROUP_NAME,
        "count_rust_blk_p_bid_d_7cf62b09ee6b0049"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cf62b09ee6b0049)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cf62b09ee6b0049)]
    fn reference_7cf62b09ee6b0049(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cf62b09ee6b0049"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fca270b061cac8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCA270B061CAC8CC,
        GROUP_NAME,
        "count_python_w_d_fca270b061cac8cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fca270b061cac8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fca270b061cac8cc)]
    fn native_fca270b061cac8cc(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fca270b061cac8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fca270b061cac8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FCA270B061CAC8CC, GROUP_NAME, "count_rust_w_d_fca270b061cac8cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fca270b061cac8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fca270b061cac8cc)]
    fn rust_fca270b061cac8cc(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fca270b061cac8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fca270b061cac8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCA270B061CAC8CC,
        GROUP_NAME,
        "count_rust_w_d_fca270b061cac8cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fca270b061cac8cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fca270b061cac8cc)]
    fn reference_fca270b061cac8cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fca270b061cac8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd2c8ce00e8fe40c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD2C8CE00E8FE40C,
        GROUP_NAME,
        "count_python_ipython_input_d_a_cd2c8ce00e8fe40c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd2c8ce00e8fe40c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd2c8ce00e8fe40c)]
    fn native_cd2c8ce00e8fe40c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd2c8ce00e8fe40c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd2c8ce00e8fe40c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD2C8CE00E8FE40C,
        GROUP_NAME,
        "count_rust_ipython_input_d_a_cd2c8ce00e8fe40c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd2c8ce00e8fe40c)]
    fn rust_cd2c8ce00e8fe40c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd2c8ce00e8fe40c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd2c8ce00e8fe40c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD2C8CE00E8FE40C,
        GROUP_NAME,
        "count_rust_ipython_input_d_a_cd2c8ce00e8fe40c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd2c8ce00e8fe40c)]
    fn reference_cd2c8ce00e8fe40c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd2c8ce00e8fe40c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf8f17c3d72365e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF8F17C3D72365E3,
        GROUP_NAME,
        "count_python_has_w_function_bf8f17c3d72365e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf8f17c3d72365e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf8f17c3d72365e3)]
    fn native_bf8f17c3d72365e3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf8f17c3d72365e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf8f17c3d72365e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF8F17C3D72365E3,
        GROUP_NAME,
        "count_rust_has_w_function_bf8f17c3d72365e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf8f17c3d72365e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf8f17c3d72365e3)]
    fn rust_bf8f17c3d72365e3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf8f17c3d72365e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf8f17c3d72365e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF8F17C3D72365E3,
        GROUP_NAME,
        "count_rust_has_w_function_bf8f17c3d72365e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf8f17c3d72365e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf8f17c3d72365e3)]
    fn reference_bf8f17c3d72365e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf8f17c3d72365e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce054d4744d94f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE054D4744D94F1F,
        GROUP_NAME,
        "count_python_pattern_ce054d4744d94f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce054d4744d94f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce054d4744d94f1f)]
    fn native_ce054d4744d94f1f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce054d4744d94f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce054d4744d94f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE054D4744D94F1F,
        GROUP_NAME,
        "count_rust_pattern_ce054d4744d94f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce054d4744d94f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce054d4744d94f1f)]
    fn rust_ce054d4744d94f1f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce054d4744d94f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce054d4744d94f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE054D4744D94F1F,
        GROUP_NAME,
        "count_rust_pattern_ce054d4744d94f1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce054d4744d94f1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce054d4744d94f1f)]
    fn reference_ce054d4744d94f1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce054d4744d94f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20d86307471b5497(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20D86307471B5497,
        GROUP_NAME,
        "count_python_w_charset_part_could_20d86307471b5497"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20d86307471b5497)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20d86307471b5497)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20d86307471b5497)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20d86307471b5497)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20d86307471b5497)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20d86307471b5497)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20d86307471b5497)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20d86307471b5497)]
    #[bench::space_run(args = (8usize), setup = setup_native_20d86307471b5497)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20d86307471b5497)]
    #[bench::alternating(args = (10usize), setup = setup_native_20d86307471b5497)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20d86307471b5497)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20d86307471b5497)]
    fn native_20d86307471b5497(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20d86307471b5497"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20d86307471b5497(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20D86307471B5497,
        GROUP_NAME,
        "count_rust_w_charset_part_could_20d86307471b5497"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20d86307471b5497)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20d86307471b5497)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20d86307471b5497)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20d86307471b5497)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20d86307471b5497)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20d86307471b5497)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20d86307471b5497)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20d86307471b5497)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20d86307471b5497)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20d86307471b5497)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20d86307471b5497)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20d86307471b5497)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20d86307471b5497)]
    fn rust_20d86307471b5497(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20d86307471b5497"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20d86307471b5497(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20D86307471B5497,
        GROUP_NAME,
        "count_rust_w_charset_part_could_20d86307471b5497"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20d86307471b5497)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20d86307471b5497)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20d86307471b5497)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20d86307471b5497)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20d86307471b5497)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20d86307471b5497)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20d86307471b5497)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20d86307471b5497)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20d86307471b5497)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20d86307471b5497)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20d86307471b5497)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20d86307471b5497)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20d86307471b5497)]
    fn reference_20d86307471b5497(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20d86307471b5497"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6206670ee5042109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6206670EE5042109,
        GROUP_NAME,
        "count_python_a_b_a_6206670ee5042109"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6206670ee5042109)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6206670ee5042109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6206670ee5042109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6206670ee5042109)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6206670ee5042109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6206670ee5042109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6206670ee5042109)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6206670ee5042109)]
    #[bench::space_run(args = (8usize), setup = setup_native_6206670ee5042109)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6206670ee5042109)]
    #[bench::alternating(args = (10usize), setup = setup_native_6206670ee5042109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6206670ee5042109)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6206670ee5042109)]
    fn native_6206670ee5042109(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6206670ee5042109"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6206670ee5042109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6206670EE5042109, GROUP_NAME, "count_rust_a_b_a_6206670ee5042109")]
    #[bench::empty(args = (0usize), setup = setup_rust_6206670ee5042109)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6206670ee5042109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6206670ee5042109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6206670ee5042109)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6206670ee5042109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6206670ee5042109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6206670ee5042109)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6206670ee5042109)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6206670ee5042109)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6206670ee5042109)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6206670ee5042109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6206670ee5042109)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6206670ee5042109)]
    fn rust_6206670ee5042109(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6206670ee5042109"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6206670ee5042109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6206670EE5042109,
        GROUP_NAME,
        "count_rust_a_b_a_6206670ee5042109"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6206670ee5042109)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6206670ee5042109)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6206670ee5042109)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6206670ee5042109)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6206670ee5042109)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6206670ee5042109)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6206670ee5042109)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6206670ee5042109)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6206670ee5042109)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6206670ee5042109)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6206670ee5042109)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6206670ee5042109)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6206670ee5042109)]
    fn reference_6206670ee5042109(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6206670ee5042109"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d91e3334f45d1a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D91E3334F45D1A01,
        GROUP_NAME,
        "count_python_a_b_d91e3334f45d1a01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::space_run(args = (8usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::alternating(args = (10usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d91e3334f45d1a01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d91e3334f45d1a01)]
    fn native_d91e3334f45d1a01(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d91e3334f45d1a01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d91e3334f45d1a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D91E3334F45D1A01, GROUP_NAME, "count_rust_a_b_d91e3334f45d1a01")]
    #[bench::empty(args = (0usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d91e3334f45d1a01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d91e3334f45d1a01)]
    fn rust_d91e3334f45d1a01(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d91e3334f45d1a01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d91e3334f45d1a01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D91E3334F45D1A01,
        GROUP_NAME,
        "count_rust_a_b_d91e3334f45d1a01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d91e3334f45d1a01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d91e3334f45d1a01)]
    fn reference_d91e3334f45d1a01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d91e3334f45d1a01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a173fb4ad01a28f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A173FB4AD01A28F,
        GROUP_NAME,
        "count_python_bitmovin_stream_b_bstream_7a173fb4ad01a28f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a173fb4ad01a28f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a173fb4ad01a28f)]
    fn native_7a173fb4ad01a28f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a173fb4ad01a28f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a173fb4ad01a28f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A173FB4AD01A28F,
        GROUP_NAME,
        "count_rust_bitmovin_stream_b_bstream_7a173fb4ad01a28f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a173fb4ad01a28f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a173fb4ad01a28f)]
    fn rust_7a173fb4ad01a28f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a173fb4ad01a28f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a173fb4ad01a28f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A173FB4AD01A28F,
        GROUP_NAME,
        "count_rust_bitmovin_stream_b_bstream_7a173fb4ad01a28f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a173fb4ad01a28f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a173fb4ad01a28f)]
    fn reference_7a173fb4ad01a28f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a173fb4ad01a28f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_580119fe63c3fa50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_580119FE63C3FA50,
        GROUP_NAME,
        "count_python_npy_no_export_s_580119fe63c3fa50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::space_run(args = (8usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::alternating(args = (10usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_580119fe63c3fa50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_580119fe63c3fa50)]
    fn native_580119fe63c3fa50(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_580119fe63c3fa50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_580119fe63c3fa50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_580119FE63C3FA50,
        GROUP_NAME,
        "count_rust_npy_no_export_s_580119fe63c3fa50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_580119fe63c3fa50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_580119fe63c3fa50)]
    fn rust_580119fe63c3fa50(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_580119fe63c3fa50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_580119fe63c3fa50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_580119FE63C3FA50,
        GROUP_NAME,
        "count_rust_npy_no_export_s_580119fe63c3fa50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_580119fe63c3fa50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_580119fe63c3fa50)]
    fn reference_580119fe63c3fa50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_580119fe63c3fa50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_106cbf79875e32b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_106CBF79875E32B7, GROUP_NAME, "count_python_d_106cbf79875e32b7")]
    #[bench::empty(args = (0usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_106cbf79875e32b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_106cbf79875e32b7)]
    fn native_106cbf79875e32b7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_106cbf79875e32b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_106cbf79875e32b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_106CBF79875E32B7, GROUP_NAME, "count_rust_d_106cbf79875e32b7")]
    #[bench::empty(args = (0usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_106cbf79875e32b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_106cbf79875e32b7)]
    fn rust_106cbf79875e32b7(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_106cbf79875e32b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_106cbf79875e32b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_106CBF79875E32B7,
        GROUP_NAME,
        "count_rust_d_106cbf79875e32b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_106cbf79875e32b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_106cbf79875e32b7)]
    fn reference_106cbf79875e32b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_106cbf79875e32b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_468746f6198b37b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_468746F6198B37B0,
        GROUP_NAME,
        "count_python_versionid_s_468746f6198b37b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_468746f6198b37b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_468746f6198b37b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_468746f6198b37b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_468746f6198b37b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_468746f6198b37b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_468746f6198b37b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_468746f6198b37b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_468746f6198b37b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_468746f6198b37b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_468746f6198b37b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_468746f6198b37b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_468746f6198b37b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_468746f6198b37b0)]
    fn native_468746f6198b37b0(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_468746f6198b37b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_468746f6198b37b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_468746F6198B37B0,
        GROUP_NAME,
        "count_rust_versionid_s_468746f6198b37b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_468746f6198b37b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_468746f6198b37b0)]
    fn rust_468746f6198b37b0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_468746f6198b37b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_468746f6198b37b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_468746F6198B37B0,
        GROUP_NAME,
        "count_rust_versionid_s_468746f6198b37b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_468746f6198b37b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_468746f6198b37b0)]
    fn reference_468746f6198b37b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_468746f6198b37b0"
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
                criterion::BenchmarkId::new(NATIVE_8998123D7553DF1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8998123d7553df1b(regime);
                    bencher.iter(|| native_8998123d7553df1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8998123D7553DF1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8998123d7553df1b(regime);
                    bencher.iter(|| rust_8998123d7553df1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8998123D7553DF1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8998123d7553df1b(regime);
                    bencher.iter(|| reference_8998123d7553df1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A121AAD3AEF2E1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a121aad3aef2e1e(regime);
                    bencher.iter(|| native_2a121aad3aef2e1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A121AAD3AEF2E1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a121aad3aef2e1e(regime);
                    bencher.iter(|| rust_2a121aad3aef2e1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A121AAD3AEF2E1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a121aad3aef2e1e(regime);
                    bencher.iter(|| reference_2a121aad3aef2e1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D426D8FC6A2C52C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d426d8fc6a2c52c(regime);
                    bencher.iter(|| native_8d426d8fc6a2c52c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D426D8FC6A2C52C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d426d8fc6a2c52c(regime);
                    bencher.iter(|| rust_8d426d8fc6a2c52c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D426D8FC6A2C52C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d426d8fc6a2c52c(regime);
                    bencher.iter(|| reference_8d426d8fc6a2c52c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_580A27237710E43D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_580a27237710e43d(regime);
                    bencher.iter(|| native_580a27237710e43d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_580A27237710E43D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_580a27237710e43d(regime);
                    bencher.iter(|| rust_580a27237710e43d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_580A27237710E43D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_580a27237710e43d(regime);
                    bencher.iter(|| reference_580a27237710e43d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D80A5270EBDB54F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d80a5270ebdb54f(regime);
                    bencher.iter(|| native_5d80a5270ebdb54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D80A5270EBDB54F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d80a5270ebdb54f(regime);
                    bencher.iter(|| rust_5d80a5270ebdb54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D80A5270EBDB54F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d80a5270ebdb54f(regime);
                    bencher.iter(|| reference_5d80a5270ebdb54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22E76A638FEF45CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22e76a638fef45cd(regime);
                    bencher.iter(|| native_22e76a638fef45cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22E76A638FEF45CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22e76a638fef45cd(regime);
                    bencher.iter(|| rust_22e76a638fef45cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22E76A638FEF45CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22e76a638fef45cd(regime);
                    bencher.iter(|| reference_22e76a638fef45cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8613A985EE1A802.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8613a985ee1a802(regime);
                    bencher.iter(|| native_e8613a985ee1a802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8613A985EE1A802.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8613a985ee1a802(regime);
                    bencher.iter(|| rust_e8613a985ee1a802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8613A985EE1A802.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8613a985ee1a802(regime);
                    bencher.iter(|| reference_e8613a985ee1a802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EB0747514E4B12B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0eb0747514e4b12b(regime);
                    bencher.iter(|| native_0eb0747514e4b12b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EB0747514E4B12B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eb0747514e4b12b(regime);
                    bencher.iter(|| rust_0eb0747514e4b12b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EB0747514E4B12B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eb0747514e4b12b(regime);
                    bencher.iter(|| reference_0eb0747514e4b12b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36D220669216981E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36d220669216981e(regime);
                    bencher.iter(|| native_36d220669216981e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36D220669216981E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36d220669216981e(regime);
                    bencher.iter(|| rust_36d220669216981e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36D220669216981E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36d220669216981e(regime);
                    bencher.iter(|| reference_36d220669216981e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BC6A4053780AD93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bc6a4053780ad93(regime);
                    bencher.iter(|| native_9bc6a4053780ad93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BC6A4053780AD93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bc6a4053780ad93(regime);
                    bencher.iter(|| rust_9bc6a4053780ad93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BC6A4053780AD93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bc6a4053780ad93(regime);
                    bencher.iter(|| reference_9bc6a4053780ad93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_843EBBF23B7AAB6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_843ebbf23b7aab6b(regime);
                    bencher.iter(|| native_843ebbf23b7aab6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_843EBBF23B7AAB6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_843ebbf23b7aab6b(regime);
                    bencher.iter(|| rust_843ebbf23b7aab6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_843EBBF23B7AAB6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_843ebbf23b7aab6b(regime);
                    bencher.iter(|| reference_843ebbf23b7aab6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6EB53BDA9A77552.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6eb53bda9a77552(regime);
                    bencher.iter(|| native_d6eb53bda9a77552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6EB53BDA9A77552.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6eb53bda9a77552(regime);
                    bencher.iter(|| rust_d6eb53bda9a77552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6EB53BDA9A77552.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6eb53bda9a77552(regime);
                    bencher.iter(|| reference_d6eb53bda9a77552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F593763A52E0DBE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f593763a52e0dbe7(regime);
                    bencher.iter(|| native_f593763a52e0dbe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F593763A52E0DBE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f593763a52e0dbe7(regime);
                    bencher.iter(|| rust_f593763a52e0dbe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F593763A52E0DBE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f593763a52e0dbe7(regime);
                    bencher.iter(|| reference_f593763a52e0dbe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F109530001B1F05A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f109530001b1f05a(regime);
                    bencher.iter(|| native_f109530001b1f05a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F109530001B1F05A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f109530001b1f05a(regime);
                    bencher.iter(|| rust_f109530001b1f05a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F109530001B1F05A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f109530001b1f05a(regime);
                    bencher.iter(|| reference_f109530001b1f05a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_866E453391213425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_866e453391213425(regime);
                    bencher.iter(|| native_866e453391213425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_866E453391213425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_866e453391213425(regime);
                    bencher.iter(|| rust_866e453391213425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_866E453391213425.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_866e453391213425(regime);
                    bencher.iter(|| reference_866e453391213425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88067897386AC98D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88067897386ac98d(regime);
                    bencher.iter(|| native_88067897386ac98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88067897386AC98D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88067897386ac98d(regime);
                    bencher.iter(|| rust_88067897386ac98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88067897386AC98D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88067897386ac98d(regime);
                    bencher.iter(|| reference_88067897386ac98d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5366D8C067DABE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5366d8c067dabe3(regime);
                    bencher.iter(|| native_f5366d8c067dabe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5366D8C067DABE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5366d8c067dabe3(regime);
                    bencher.iter(|| rust_f5366d8c067dabe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5366D8C067DABE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5366d8c067dabe3(regime);
                    bencher.iter(|| reference_f5366d8c067dabe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B71E6AFD80576159.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b71e6afd80576159(regime);
                    bencher.iter(|| native_b71e6afd80576159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B71E6AFD80576159.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b71e6afd80576159(regime);
                    bencher.iter(|| rust_b71e6afd80576159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B71E6AFD80576159.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b71e6afd80576159(regime);
                    bencher.iter(|| reference_b71e6afd80576159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_345916534755B9C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_345916534755b9c6(regime);
                    bencher.iter(|| native_345916534755b9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_345916534755B9C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_345916534755b9c6(regime);
                    bencher.iter(|| rust_345916534755b9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_345916534755B9C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_345916534755b9c6(regime);
                    bencher.iter(|| reference_345916534755b9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B346B4D01461434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b346b4d01461434(regime);
                    bencher.iter(|| native_1b346b4d01461434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B346B4D01461434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b346b4d01461434(regime);
                    bencher.iter(|| rust_1b346b4d01461434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B346B4D01461434.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b346b4d01461434(regime);
                    bencher.iter(|| reference_1b346b4d01461434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CF62B09EE6B0049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cf62b09ee6b0049(regime);
                    bencher.iter(|| native_7cf62b09ee6b0049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CF62B09EE6B0049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cf62b09ee6b0049(regime);
                    bencher.iter(|| rust_7cf62b09ee6b0049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CF62B09EE6B0049.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cf62b09ee6b0049(regime);
                    bencher.iter(|| reference_7cf62b09ee6b0049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCA270B061CAC8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fca270b061cac8cc(regime);
                    bencher.iter(|| native_fca270b061cac8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCA270B061CAC8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fca270b061cac8cc(regime);
                    bencher.iter(|| rust_fca270b061cac8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCA270B061CAC8CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fca270b061cac8cc(regime);
                    bencher.iter(|| reference_fca270b061cac8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD2C8CE00E8FE40C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd2c8ce00e8fe40c(regime);
                    bencher.iter(|| native_cd2c8ce00e8fe40c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD2C8CE00E8FE40C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd2c8ce00e8fe40c(regime);
                    bencher.iter(|| rust_cd2c8ce00e8fe40c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD2C8CE00E8FE40C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd2c8ce00e8fe40c(regime);
                    bencher.iter(|| reference_cd2c8ce00e8fe40c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF8F17C3D72365E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf8f17c3d72365e3(regime);
                    bencher.iter(|| native_bf8f17c3d72365e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF8F17C3D72365E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf8f17c3d72365e3(regime);
                    bencher.iter(|| rust_bf8f17c3d72365e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF8F17C3D72365E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf8f17c3d72365e3(regime);
                    bencher.iter(|| reference_bf8f17c3d72365e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE054D4744D94F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce054d4744d94f1f(regime);
                    bencher.iter(|| native_ce054d4744d94f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE054D4744D94F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce054d4744d94f1f(regime);
                    bencher.iter(|| rust_ce054d4744d94f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE054D4744D94F1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce054d4744d94f1f(regime);
                    bencher.iter(|| reference_ce054d4744d94f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20D86307471B5497.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20d86307471b5497(regime);
                    bencher.iter(|| native_20d86307471b5497(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20D86307471B5497.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20d86307471b5497(regime);
                    bencher.iter(|| rust_20d86307471b5497(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20D86307471B5497.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20d86307471b5497(regime);
                    bencher.iter(|| reference_20d86307471b5497(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6206670EE5042109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6206670ee5042109(regime);
                    bencher.iter(|| native_6206670ee5042109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6206670EE5042109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6206670ee5042109(regime);
                    bencher.iter(|| rust_6206670ee5042109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6206670EE5042109.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6206670ee5042109(regime);
                    bencher.iter(|| reference_6206670ee5042109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D91E3334F45D1A01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d91e3334f45d1a01(regime);
                    bencher.iter(|| native_d91e3334f45d1a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D91E3334F45D1A01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d91e3334f45d1a01(regime);
                    bencher.iter(|| rust_d91e3334f45d1a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D91E3334F45D1A01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d91e3334f45d1a01(regime);
                    bencher.iter(|| reference_d91e3334f45d1a01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A173FB4AD01A28F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a173fb4ad01a28f(regime);
                    bencher.iter(|| native_7a173fb4ad01a28f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A173FB4AD01A28F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a173fb4ad01a28f(regime);
                    bencher.iter(|| rust_7a173fb4ad01a28f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A173FB4AD01A28F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a173fb4ad01a28f(regime);
                    bencher.iter(|| reference_7a173fb4ad01a28f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_580119FE63C3FA50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_580119fe63c3fa50(regime);
                    bencher.iter(|| native_580119fe63c3fa50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_580119FE63C3FA50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_580119fe63c3fa50(regime);
                    bencher.iter(|| rust_580119fe63c3fa50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_580119FE63C3FA50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_580119fe63c3fa50(regime);
                    bencher.iter(|| reference_580119fe63c3fa50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_106CBF79875E32B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_106cbf79875e32b7(regime);
                    bencher.iter(|| native_106cbf79875e32b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_106CBF79875E32B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_106cbf79875e32b7(regime);
                    bencher.iter(|| rust_106cbf79875e32b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_106CBF79875E32B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_106cbf79875e32b7(regime);
                    bencher.iter(|| reference_106cbf79875e32b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_468746F6198B37B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_468746f6198b37b0(regime);
                    bencher.iter(|| native_468746f6198b37b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_468746F6198B37B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_468746f6198b37b0(regime);
                    bencher.iter(|| rust_468746f6198b37b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_468746F6198B37B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_468746f6198b37b0(regime);
                    bencher.iter(|| reference_468746f6198b37b0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8998123D7553DF1B , RUST_8998123D7553DF1B , REFERENCE_8998123D7553DF1B , NATIVE_2A121AAD3AEF2E1E , RUST_2A121AAD3AEF2E1E , REFERENCE_2A121AAD3AEF2E1E , NATIVE_8D426D8FC6A2C52C , RUST_8D426D8FC6A2C52C , REFERENCE_8D426D8FC6A2C52C , NATIVE_580A27237710E43D , RUST_580A27237710E43D , REFERENCE_580A27237710E43D , NATIVE_5D80A5270EBDB54F , RUST_5D80A5270EBDB54F , REFERENCE_5D80A5270EBDB54F , NATIVE_22E76A638FEF45CD , RUST_22E76A638FEF45CD , REFERENCE_22E76A638FEF45CD , NATIVE_E8613A985EE1A802 , RUST_E8613A985EE1A802 , REFERENCE_E8613A985EE1A802 , NATIVE_0EB0747514E4B12B , RUST_0EB0747514E4B12B , REFERENCE_0EB0747514E4B12B , NATIVE_36D220669216981E , RUST_36D220669216981E , REFERENCE_36D220669216981E , NATIVE_9BC6A4053780AD93 , RUST_9BC6A4053780AD93 , REFERENCE_9BC6A4053780AD93 , NATIVE_843EBBF23B7AAB6B , RUST_843EBBF23B7AAB6B , REFERENCE_843EBBF23B7AAB6B , NATIVE_D6EB53BDA9A77552 , RUST_D6EB53BDA9A77552 , REFERENCE_D6EB53BDA9A77552 , NATIVE_F593763A52E0DBE7 , RUST_F593763A52E0DBE7 , REFERENCE_F593763A52E0DBE7 , NATIVE_F109530001B1F05A , RUST_F109530001B1F05A , REFERENCE_F109530001B1F05A , NATIVE_866E453391213425 , RUST_866E453391213425 , REFERENCE_866E453391213425 , NATIVE_88067897386AC98D , RUST_88067897386AC98D , REFERENCE_88067897386AC98D , NATIVE_F5366D8C067DABE3 , RUST_F5366D8C067DABE3 , REFERENCE_F5366D8C067DABE3 , NATIVE_B71E6AFD80576159 , RUST_B71E6AFD80576159 , REFERENCE_B71E6AFD80576159 , NATIVE_345916534755B9C6 , RUST_345916534755B9C6 , REFERENCE_345916534755B9C6 , NATIVE_1B346B4D01461434 , RUST_1B346B4D01461434 , REFERENCE_1B346B4D01461434 , NATIVE_7CF62B09EE6B0049 , RUST_7CF62B09EE6B0049 , REFERENCE_7CF62B09EE6B0049 , NATIVE_FCA270B061CAC8CC , RUST_FCA270B061CAC8CC , REFERENCE_FCA270B061CAC8CC , NATIVE_CD2C8CE00E8FE40C , RUST_CD2C8CE00E8FE40C , REFERENCE_CD2C8CE00E8FE40C , NATIVE_BF8F17C3D72365E3 , RUST_BF8F17C3D72365E3 , REFERENCE_BF8F17C3D72365E3 , NATIVE_CE054D4744D94F1F , RUST_CE054D4744D94F1F , REFERENCE_CE054D4744D94F1F , NATIVE_20D86307471B5497 , RUST_20D86307471B5497 , REFERENCE_20D86307471B5497 , NATIVE_6206670EE5042109 , RUST_6206670EE5042109 , REFERENCE_6206670EE5042109 , NATIVE_D91E3334F45D1A01 , RUST_D91E3334F45D1A01 , REFERENCE_D91E3334F45D1A01 , NATIVE_7A173FB4AD01A28F , RUST_7A173FB4AD01A28F , REFERENCE_7A173FB4AD01A28F , NATIVE_580119FE63C3FA50 , RUST_580119FE63C3FA50 , REFERENCE_580119FE63C3FA50 , NATIVE_106CBF79875E32B7 , RUST_106CBF79875E32B7 , REFERENCE_106CBF79875E32B7 , NATIVE_468746F6198B37B0 , RUST_468746F6198B37B0 , REFERENCE_468746F6198B37B0] , } , } ,);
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
