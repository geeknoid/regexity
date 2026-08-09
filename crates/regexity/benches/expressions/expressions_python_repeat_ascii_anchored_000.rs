//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_anchored_000";
regexity::regex!(Native0, "(^[\\t ]+)", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(^[\\t ]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^_*[A-Z])", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^_*[A-Z])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(@[a-zA-Z0-9_])[a-zA-Z0-9_]*\\b", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(@[a-zA-Z0-9_])[a-zA-Z0-9_]*\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "((?:\\[\\])*)$", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "((?:\\[\\])*)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\.)([0-9]{3})$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\.)([0-9]{3})$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([ \\t]*#*)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([ \\t]*#*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(@[a-z0-9-~][a-z0-9-._~]*)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(@[a-z0-9-~][a-z0-9-._~]*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(?P<outpost_name>[a-zA-Z0-9\\-]{1,63})[/:]accesspoint[/:](?P<accesspoint_name>[a-zA-Z0-9\\-]{1,63}$)",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(?P<outpost_name>[a-zA-Z0-9\\-]{1,63})[/:]accesspoint[/:](?P<accesspoint_name>[a-zA-Z0-9\\-]{1,63}$)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^([ \\t]*)", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^([ \\t]*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\b[0-9a-f]{5,40}\\b$", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\b[0-9a-f]{5,40}\\b$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[A-Za-z0-9][A-Za-z0-9.-]*$", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[A-Za-z0-9][A-Za-z0-9.-]*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[A-Za-z0-9][A-Za-z0-9._:/\\[\\]-]*$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[A-Za-z0-9][A-Za-z0-9._:/\\[\\]-]*$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-z_][a-z0-9_]*$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-z_][a-z0-9_]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[A-Za-z0-9][A-Za-z0-9_.-]*$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[A-Za-z0-9][A-Za-z0-9_.-]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[A-Za-z][0-9A-Za-z_]*$", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[A-Za-z][0-9A-Za-z_]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-z][a-z0-9_]*$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-z][a-z0-9_]*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[A-Za-z_][A-Za-z0-9_]*=", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[A-Za-z_][A-Za-z0-9_]*=", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[A-Za-z0-9][A-Za-z0-9._-]*/[A-Za-z0-9][A-Za-z0-9._-]*$",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[A-Za-z0-9][A-Za-z0-9._-]*/[A-Za-z0-9][A-Za-z0-9._-]*$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[A-Z0-9][A-Z0-9._-]*/[A-Z0-9][A-Z0-9._-]*$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[A-Z0-9][A-Z0-9._-]*/[A-Z0-9][A-Z0-9._-]*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^[A-Za-z0-9][A-Za-z0-9_.-]{0,127}$",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[A-Za-z0-9][A-Za-z0-9_.-]{0,127}$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^[A-Za-z0-9][A-Za-z0-9_.@:-]{0,254}$",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^[A-Za-z0-9][A-Za-z0-9_.@:-]{0,254}$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^[!#$%&\\'()*+\\-./0-9:<=>?@A-Z\\[\\]^_`a-z{|}~]+$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^[!#$%&\\'()*+\\-./0-9:<=>?@A-Z\\[\\]^_`a-z{|}~]+$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[A-Za-z0-9.-]+$", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[A-Za-z0-9.-]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[A-Za-z0-9\\.\\-]+$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[A-Za-z0-9\\.\\-]+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[ugo]+$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[ugo]+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[A-Za-z0-9_-]+$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[A-Za-z0-9_-]+$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[A-Za-z0-9+=,.@_-]+$", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[A-Za-z0-9+=,.@_-]+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[A-Za-z0-9._~+/=-]+$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[A-Za-z0-9._~+/=-]+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^[0-9A-Za-z!#\\$%&'\\*\\+\\-\\.\\^_`\\|~]+$",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^[0-9A-Za-z!#\\$%&'\\*\\+\\-\\.\\^_`\\|~]+$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[A-Za-z0-9._\\-*?/\\[\\]]+$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[A-Za-z0-9._\\-*?/\\[\\]]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[A-Z0-9_$]+$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[A-Z0-9_$]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2901usize,
        id: "cadbc7b35ada5f47",
        pattern: "(^[\\t ]+)",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/utils/misc.py#L258",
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
        index: 2921usize,
        id: "6f75d07335b3b69f",
        pattern: "(^_*[A-Z])",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/alias_generators.py#L40",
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
        index: 1785usize,
        id: "a3b1298594c41a7e",
        pattern: "(@[a-zA-Z0-9_])[a-zA-Z0-9_]*\\b",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L27",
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
        index: 558usize,
        id: "9b8677681d9e0160",
        pattern: "((?:\\[\\])*)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L4497",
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
        index: 2613usize,
        id: "1bf644fd297a8c44",
        pattern: "(\\.)([0-9]{3})$",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/lang/es/lemmatizer.py#L267",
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
        index: 9611usize,
        id: "91426cf1f0b64f21",
        pattern: "^([ \\t]*#*)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/format.py#L194",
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
        index: 9522usize,
        id: "a19429cbc76a0e9b",
        pattern: "^(@[a-z0-9-~][a-z0-9-._~]*)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/codeartifact/login.py#L471",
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
        index: 9494usize,
        id: "b2f939b4f7e9e917",
        pattern: "^(?P<outpost_name>[a-zA-Z0-9\\-]{1,63})[/:]accesspoint[/:](?P<accesspoint_name>[a-zA-Z0-9\\-]{1,63}$)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/utils.py#L2156",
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
        index: 9612usize,
        id: "38496bb52a95c26a",
        pattern: "^([ \\t]*)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/format.py#L185",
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
        index: 11956usize,
        id: "580a92e3625e7b40",
        pattern: "^\\b[0-9a-f]{5,40}\\b$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/vcs/git/backend.py#L81",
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
        index: 15528usize,
        id: "0713daf3b90f609c",
        pattern: "^[A-Za-z0-9][A-Za-z0-9.-]*$",
        engine: "Python re",
        url: "https://github.com/frankichen/github_mcp/blob/ba5482cf641a085374e88c4ef75a5317956d2df5/services/private-ci-agent/private_ci_agent/podman.py#L23",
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
        index: 15486usize,
        id: "0894a8f1d5c54d88",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._:/\\[\\]-]*$",
        engine: "Python re",
        url: "https://github.com/McClain-Thiel/OmniSci/blob/922625532f94df5ec745affe5f52a751e296a2e2/omnigent/model_override.py#L26",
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
        index: 11664usize,
        id: "45ceb92a60189c63",
        pattern: "^[a-z_][a-z0-9_]*$",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/tempita/_tempita.py#L43",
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
        index: 15411usize,
        id: "762753859fa50dcb",
        pattern: "^[A-Za-z0-9][A-Za-z0-9_.-]*$",
        engine: "Python re",
        url: "https://github.com/strands-labs/robots/blob/6adfb95f50783dcbf70e965c205c82b94a3fcf92/examples/fleet/capabilities.py#L30",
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
        index: 11202usize,
        id: "91058bdf95553522",
        pattern: "^[A-Za-z][0-9A-Za-z_]*$",
        engine: "Python re",
        url: "https://github.com/networkx/networkx/blob/cfc6b79fc53f583aa15a79b2187ae30bd4f480ed/networkx/readwrite/gml.py#L712",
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
        index: 15606usize,
        id: "c31f08a12f21bfb2",
        pattern: "^[a-z][a-z0-9_]*$",
        engine: "Python re",
        url: "https://github.com/itoh-shun/rig/blob/9e764c9d0c979542541b47a5b8d17fa29d66b919/rig_workbench/orchestrate/providers.py#L1218",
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
        index: 15096usize,
        id: "7000affb6b75e61a",
        pattern: "^[A-Za-z_][A-Za-z0-9_]*=",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L147",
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
        index: 15087usize,
        id: "9504cae24c3a2cc2",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._-]*/[A-Za-z0-9][A-Za-z0-9._-]*$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L17",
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
        index: 15138usize,
        id: "bece36c601f52d16",
        pattern: "^[A-Z0-9][A-Z0-9._-]*/[A-Z0-9][A-Z0-9._-]*$",
        engine: "Python re",
        url: "https://github.com/Ax-07/crypto-scanner-v2/blob/305c91a6d4d1fa0c6d9c60e366fd7ce2137d0c2c/backend/app/api/candles.py#L31",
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
        index: 15135usize,
        id: "eaffaeefbd92bfa1",
        pattern: "^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$",
        engine: "Python re",
        url: "https://github.com/OCHOLA-EDDYPHIL/reconcile/blob/0086db96fb8822e4c9b5c17005c59d6c330d2693/reconcile/interfaces/api_client.py#L46",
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
        index: 15073usize,
        id: "f3a762afb2b1060f",
        pattern: "^[A-Za-z0-9][A-Za-z0-9_.-]{0,127}$",
        engine: "Python re",
        url: "https://github.com/vllm-project/semantic-router/blob/2d3e315b04148ae8ba2ff99b7618ddc172a3fd37/src/vllm-sr/cli/recipe_topology_contract.py#L16",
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
        index: 15610usize,
        id: "fa252d4f481ac322",
        pattern: "^[A-Za-z0-9][A-Za-z0-9_.@:-]{0,254}$",
        engine: "Python re",
        url: "https://github.com/Nessusd/AntiZapret-VPN-ipv6/blob/340b67c8ec97e6be59fc9495ec381a2dbae9b070/setup/opt/AdminAntizapret/core/services/restore_manager.py#L21",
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
        index: 10933usize,
        id: "1b307708641ebf57",
        pattern: "^[!#$%&\\'()*+\\-./0-9:<=>?@A-Z\\[\\]^_`a-z{|}~]+$",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/_cookie_helpers.py#L28",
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
        index: 11174usize,
        id: "2a1eea1fc3e1f843",
        pattern: "^[A-Za-z0-9.-]+$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/licenses/__init__.py#L51",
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
        index: 11179usize,
        id: "2aae45187bdb9327",
        pattern: "^[A-Za-z0-9\\.\\-]+$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/serialize.py#L67",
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
        index: 11681usize,
        id: "5148d81ca84af861",
        pattern: "^[ugo]+$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/basic.py#L197",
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
        index: 11182usize,
        id: "8353acabc6fc31bc",
        pattern: "^[A-Za-z0-9_-]+$",
        engine: "Python re",
        url: "https://github.com/python-telegram-bot/python-telegram-bot/blob/d3b69d2e9fb7af6c796f84516cfda751752c7cb7/src/telegram/helpers.py#L196",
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
        index: 11169usize,
        id: "98c39877b4d5a41e",
        pattern: "^[A-Za-z0-9+=,.@_-]+$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/codedeploy/utils.py#L61",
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
        index: 15090usize,
        id: "9fd1ca16d752b44d",
        pattern: "^[A-Za-z0-9._~+/=-]+$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L23",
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
        index: 11033usize,
        id: "b48dc1a0e7fa21b5",
        pattern: "^[0-9A-Za-z!#\\$%&'\\*\\+\\-\\.\\^_`\\|~]+$",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_urldispatcher.py#L66",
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
        index: 15088usize,
        id: "b512c3ba46c1833e",
        pattern: "^[A-Za-z0-9._\\-*?/\\[\\]]+$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L19",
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
        index: 11150usize,
        id: "bc498946cb4bbb99",
        pattern: "^[A-Z0-9_$]+$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L255",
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
    fn setup_native_cadbc7b35ada5f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CADBC7B35ADA5F47, GROUP_NAME, "count_python_t_cadbc7b35ada5f47")]
    #[bench::empty(args = (0usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::space_run(args = (8usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::alternating(args = (10usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cadbc7b35ada5f47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cadbc7b35ada5f47)]
    fn native_cadbc7b35ada5f47(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cadbc7b35ada5f47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cadbc7b35ada5f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CADBC7B35ADA5F47, GROUP_NAME, "count_rust_t_cadbc7b35ada5f47")]
    #[bench::empty(args = (0usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cadbc7b35ada5f47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cadbc7b35ada5f47)]
    fn rust_cadbc7b35ada5f47(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cadbc7b35ada5f47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cadbc7b35ada5f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CADBC7B35ADA5F47,
        GROUP_NAME,
        "count_rust_t_cadbc7b35ada5f47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cadbc7b35ada5f47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cadbc7b35ada5f47)]
    fn reference_cadbc7b35ada5f47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cadbc7b35ada5f47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f75d07335b3b69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F75D07335B3B69F, GROUP_NAME, "count_rust_a_z_6f75d07335b3b69f")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f75d07335b3b69f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f75d07335b3b69f)]
    fn rust_6f75d07335b3b69f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f75d07335b3b69f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f75d07335b3b69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F75D07335B3B69F,
        GROUP_NAME,
        "count_rust_a_z_6f75d07335b3b69f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f75d07335b3b69f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f75d07335b3b69f)]
    fn reference_6f75d07335b3b69f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f75d07335b3b69f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3b1298594c41a7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3B1298594C41A7E,
        GROUP_NAME,
        "count_python_a_za_z0_9_a3b1298594c41a7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3b1298594c41a7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3b1298594c41a7e)]
    fn native_a3b1298594c41a7e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3b1298594c41a7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3b1298594c41a7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3B1298594C41A7E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a3b1298594c41a7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3b1298594c41a7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3b1298594c41a7e)]
    fn rust_a3b1298594c41a7e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3b1298594c41a7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3b1298594c41a7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3B1298594C41A7E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a3b1298594c41a7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3b1298594c41a7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3b1298594c41a7e)]
    fn reference_a3b1298594c41a7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3b1298594c41a7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b8677681d9e0160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B8677681D9E0160,
        GROUP_NAME,
        "count_python_pattern_9b8677681d9e0160"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b8677681d9e0160)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b8677681d9e0160)]
    fn native_9b8677681d9e0160(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b8677681d9e0160"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b8677681d9e0160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B8677681D9E0160,
        GROUP_NAME,
        "count_rust_pattern_9b8677681d9e0160"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b8677681d9e0160)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b8677681d9e0160)]
    fn rust_9b8677681d9e0160(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b8677681d9e0160"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b8677681d9e0160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B8677681D9E0160,
        GROUP_NAME,
        "count_rust_pattern_9b8677681d9e0160"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b8677681d9e0160)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b8677681d9e0160)]
    fn reference_9b8677681d9e0160(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b8677681d9e0160"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1bf644fd297a8c44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BF644FD297A8C44,
        GROUP_NAME,
        "count_python_0_9_3_1bf644fd297a8c44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bf644fd297a8c44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bf644fd297a8c44)]
    fn native_1bf644fd297a8c44(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bf644fd297a8c44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bf644fd297a8c44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1BF644FD297A8C44, GROUP_NAME, "count_rust_0_9_3_1bf644fd297a8c44")]
    #[bench::empty(args = (0usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bf644fd297a8c44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bf644fd297a8c44)]
    fn rust_1bf644fd297a8c44(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bf644fd297a8c44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bf644fd297a8c44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BF644FD297A8C44,
        GROUP_NAME,
        "count_rust_0_9_3_1bf644fd297a8c44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bf644fd297a8c44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bf644fd297a8c44)]
    fn reference_1bf644fd297a8c44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bf644fd297a8c44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91426cf1f0b64f21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_91426CF1F0B64F21, GROUP_NAME, "count_python_t_91426cf1f0b64f21")]
    #[bench::empty(args = (0usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::space_run(args = (8usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::alternating(args = (10usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91426cf1f0b64f21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91426cf1f0b64f21)]
    fn native_91426cf1f0b64f21(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91426cf1f0b64f21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91426cf1f0b64f21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_91426CF1F0B64F21, GROUP_NAME, "count_rust_t_91426cf1f0b64f21")]
    #[bench::empty(args = (0usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91426cf1f0b64f21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91426cf1f0b64f21)]
    fn rust_91426cf1f0b64f21(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91426cf1f0b64f21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91426cf1f0b64f21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91426CF1F0B64F21,
        GROUP_NAME,
        "count_rust_t_91426cf1f0b64f21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91426cf1f0b64f21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91426cf1f0b64f21)]
    fn reference_91426cf1f0b64f21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91426cf1f0b64f21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a19429cbc76a0e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A19429CBC76A0E9B,
        GROUP_NAME,
        "count_python_a_z0_9_a_a19429cbc76a0e9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a19429cbc76a0e9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a19429cbc76a0e9b)]
    fn native_a19429cbc76a0e9b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a19429cbc76a0e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a19429cbc76a0e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A19429CBC76A0E9B,
        GROUP_NAME,
        "count_rust_a_z0_9_a_a19429cbc76a0e9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a19429cbc76a0e9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a19429cbc76a0e9b)]
    fn rust_a19429cbc76a0e9b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a19429cbc76a0e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a19429cbc76a0e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A19429CBC76A0E9B,
        GROUP_NAME,
        "count_rust_a_z0_9_a_a19429cbc76a0e9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a19429cbc76a0e9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a19429cbc76a0e9b)]
    fn reference_a19429cbc76a0e9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a19429cbc76a0e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2f939b4f7e9e917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2F939B4F7E9E917,
        GROUP_NAME,
        "count_python_p_outpost_name_a_b2f939b4f7e9e917"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2f939b4f7e9e917)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2f939b4f7e9e917)]
    fn native_b2f939b4f7e9e917(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2f939b4f7e9e917"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2f939b4f7e9e917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2F939B4F7E9E917,
        GROUP_NAME,
        "count_rust_p_outpost_name_a_b2f939b4f7e9e917"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2f939b4f7e9e917)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2f939b4f7e9e917)]
    fn rust_b2f939b4f7e9e917(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2f939b4f7e9e917"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2f939b4f7e9e917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2F939B4F7E9E917,
        GROUP_NAME,
        "count_rust_p_outpost_name_a_b2f939b4f7e9e917"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2f939b4f7e9e917)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2f939b4f7e9e917)]
    fn reference_b2f939b4f7e9e917(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2f939b4f7e9e917"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38496bb52a95c26a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_38496BB52A95C26A, GROUP_NAME, "count_python_t_38496bb52a95c26a")]
    #[bench::empty(args = (0usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::space_run(args = (8usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::alternating(args = (10usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38496bb52a95c26a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38496bb52a95c26a)]
    fn native_38496bb52a95c26a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38496bb52a95c26a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38496bb52a95c26a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_38496BB52A95C26A, GROUP_NAME, "count_rust_t_38496bb52a95c26a")]
    #[bench::empty(args = (0usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38496bb52a95c26a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38496bb52a95c26a)]
    fn rust_38496bb52a95c26a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38496bb52a95c26a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38496bb52a95c26a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38496BB52A95C26A,
        GROUP_NAME,
        "count_rust_t_38496bb52a95c26a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38496bb52a95c26a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38496bb52a95c26a)]
    fn reference_38496bb52a95c26a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38496bb52a95c26a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_580a92e3625e7b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_580A92E3625E7B40,
        GROUP_NAME,
        "count_python_b_0_9a_f_580a92e3625e7b40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::space_run(args = (8usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::alternating(args = (10usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_580a92e3625e7b40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_580a92e3625e7b40)]
    fn native_580a92e3625e7b40(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_580a92e3625e7b40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_580a92e3625e7b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_580A92E3625E7B40,
        GROUP_NAME,
        "count_rust_b_0_9a_f_580a92e3625e7b40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_580a92e3625e7b40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_580a92e3625e7b40)]
    fn rust_580a92e3625e7b40(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_580a92e3625e7b40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_580a92e3625e7b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_580A92E3625E7B40,
        GROUP_NAME,
        "count_rust_b_0_9a_f_580a92e3625e7b40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_580a92e3625e7b40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_580a92e3625e7b40)]
    fn reference_580a92e3625e7b40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_580a92e3625e7b40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0713daf3b90f609c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0713DAF3B90F609C,
        GROUP_NAME,
        "count_python_a_za_z0_9_0713daf3b90f609c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0713daf3b90f609c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0713daf3b90f609c)]
    fn native_0713daf3b90f609c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0713daf3b90f609c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0713daf3b90f609c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0713DAF3B90F609C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0713daf3b90f609c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0713daf3b90f609c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0713daf3b90f609c)]
    fn rust_0713daf3b90f609c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0713daf3b90f609c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0713daf3b90f609c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0713DAF3B90F609C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0713daf3b90f609c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0713daf3b90f609c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0713daf3b90f609c)]
    fn reference_0713daf3b90f609c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0713daf3b90f609c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0894a8f1d5c54d88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0894A8F1D5C54D88,
        GROUP_NAME,
        "count_python_a_za_z0_9_0894a8f1d5c54d88"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::space_run(args = (8usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::alternating(args = (10usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0894a8f1d5c54d88)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0894a8f1d5c54d88)]
    fn native_0894a8f1d5c54d88(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0894a8f1d5c54d88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0894a8f1d5c54d88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0894A8F1D5C54D88,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0894a8f1d5c54d88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0894a8f1d5c54d88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0894a8f1d5c54d88)]
    fn rust_0894a8f1d5c54d88(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0894a8f1d5c54d88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0894a8f1d5c54d88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0894A8F1D5C54D88,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0894a8f1d5c54d88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0894a8f1d5c54d88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0894a8f1d5c54d88)]
    fn reference_0894a8f1d5c54d88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0894a8f1d5c54d88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45ceb92a60189c63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45CEB92A60189C63,
        GROUP_NAME,
        "count_python_a_z_a_z0_45ceb92a60189c63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::space_run(args = (8usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::alternating(args = (10usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45ceb92a60189c63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45ceb92a60189c63)]
    fn native_45ceb92a60189c63(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45ceb92a60189c63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45ceb92a60189c63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45CEB92A60189C63,
        GROUP_NAME,
        "count_rust_a_z_a_z0_45ceb92a60189c63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45ceb92a60189c63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45ceb92a60189c63)]
    fn rust_45ceb92a60189c63(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45ceb92a60189c63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45ceb92a60189c63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45CEB92A60189C63,
        GROUP_NAME,
        "count_rust_a_z_a_z0_45ceb92a60189c63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45ceb92a60189c63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45ceb92a60189c63)]
    fn reference_45ceb92a60189c63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45ceb92a60189c63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_762753859fa50dcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_762753859FA50DCB,
        GROUP_NAME,
        "count_python_a_za_z0_9_762753859fa50dcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_762753859fa50dcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_762753859fa50dcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_762753859fa50dcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_762753859fa50dcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_762753859fa50dcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_762753859fa50dcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_762753859fa50dcb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_762753859fa50dcb)]
    #[bench::space_run(args = (8usize), setup = setup_native_762753859fa50dcb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_762753859fa50dcb)]
    #[bench::alternating(args = (10usize), setup = setup_native_762753859fa50dcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_762753859fa50dcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_762753859fa50dcb)]
    fn native_762753859fa50dcb(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_762753859fa50dcb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_762753859fa50dcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_762753859FA50DCB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_762753859fa50dcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_762753859fa50dcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_762753859fa50dcb)]
    fn rust_762753859fa50dcb(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_762753859fa50dcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_762753859fa50dcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_762753859FA50DCB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_762753859fa50dcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_762753859fa50dcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_762753859fa50dcb)]
    fn reference_762753859fa50dcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_762753859fa50dcb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91058bdf95553522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91058BDF95553522,
        GROUP_NAME,
        "count_python_a_za_z_0_91058bdf95553522"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91058bdf95553522)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91058bdf95553522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91058bdf95553522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91058bdf95553522)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91058bdf95553522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91058bdf95553522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91058bdf95553522)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91058bdf95553522)]
    #[bench::space_run(args = (8usize), setup = setup_native_91058bdf95553522)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91058bdf95553522)]
    #[bench::alternating(args = (10usize), setup = setup_native_91058bdf95553522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91058bdf95553522)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91058bdf95553522)]
    fn native_91058bdf95553522(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91058bdf95553522"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91058bdf95553522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91058BDF95553522,
        GROUP_NAME,
        "count_rust_a_za_z_0_91058bdf95553522"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91058bdf95553522)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91058bdf95553522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91058bdf95553522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91058bdf95553522)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91058bdf95553522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91058bdf95553522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91058bdf95553522)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91058bdf95553522)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91058bdf95553522)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91058bdf95553522)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91058bdf95553522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91058bdf95553522)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91058bdf95553522)]
    fn rust_91058bdf95553522(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91058bdf95553522"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91058bdf95553522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91058BDF95553522,
        GROUP_NAME,
        "count_rust_a_za_z_0_91058bdf95553522"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91058bdf95553522)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91058bdf95553522)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91058bdf95553522)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91058bdf95553522)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91058bdf95553522)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91058bdf95553522)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91058bdf95553522)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91058bdf95553522)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91058bdf95553522)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91058bdf95553522)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91058bdf95553522)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91058bdf95553522)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91058bdf95553522)]
    fn reference_91058bdf95553522(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91058bdf95553522"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c31f08a12f21bfb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C31F08A12F21BFB2,
        GROUP_NAME,
        "count_python_a_z_a_z0_c31f08a12f21bfb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c31f08a12f21bfb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c31f08a12f21bfb2)]
    fn native_c31f08a12f21bfb2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c31f08a12f21bfb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c31f08a12f21bfb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C31F08A12F21BFB2,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c31f08a12f21bfb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c31f08a12f21bfb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c31f08a12f21bfb2)]
    fn rust_c31f08a12f21bfb2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c31f08a12f21bfb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c31f08a12f21bfb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C31F08A12F21BFB2,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c31f08a12f21bfb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c31f08a12f21bfb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c31f08a12f21bfb2)]
    fn reference_c31f08a12f21bfb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c31f08a12f21bfb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7000affb6b75e61a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7000AFFB6B75E61A,
        GROUP_NAME,
        "count_rust_a_za_z_a_7000affb6b75e61a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7000affb6b75e61a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7000affb6b75e61a)]
    fn rust_7000affb6b75e61a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7000affb6b75e61a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7000affb6b75e61a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7000AFFB6B75E61A,
        GROUP_NAME,
        "count_rust_a_za_z_a_7000affb6b75e61a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7000affb6b75e61a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7000affb6b75e61a)]
    fn reference_7000affb6b75e61a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7000affb6b75e61a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9504cae24c3a2cc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9504CAE24C3A2CC2,
        GROUP_NAME,
        "count_python_a_za_z0_9_9504cae24c3a2cc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9504cae24c3a2cc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9504cae24c3a2cc2)]
    fn native_9504cae24c3a2cc2(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9504cae24c3a2cc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9504cae24c3a2cc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9504CAE24C3A2CC2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9504cae24c3a2cc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9504cae24c3a2cc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9504cae24c3a2cc2)]
    fn rust_9504cae24c3a2cc2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9504cae24c3a2cc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9504cae24c3a2cc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9504CAE24C3A2CC2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9504cae24c3a2cc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9504cae24c3a2cc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9504cae24c3a2cc2)]
    fn reference_9504cae24c3a2cc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9504cae24c3a2cc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bece36c601f52d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BECE36C601F52D16,
        GROUP_NAME,
        "count_python_a_z0_9_a_bece36c601f52d16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bece36c601f52d16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bece36c601f52d16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bece36c601f52d16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bece36c601f52d16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bece36c601f52d16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bece36c601f52d16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bece36c601f52d16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bece36c601f52d16)]
    #[bench::space_run(args = (8usize), setup = setup_native_bece36c601f52d16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bece36c601f52d16)]
    #[bench::alternating(args = (10usize), setup = setup_native_bece36c601f52d16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bece36c601f52d16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bece36c601f52d16)]
    fn native_bece36c601f52d16(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bece36c601f52d16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bece36c601f52d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BECE36C601F52D16,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bece36c601f52d16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bece36c601f52d16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bece36c601f52d16)]
    fn rust_bece36c601f52d16(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bece36c601f52d16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bece36c601f52d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BECE36C601F52D16,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bece36c601f52d16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bece36c601f52d16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bece36c601f52d16)]
    fn reference_bece36c601f52d16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bece36c601f52d16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaffaeefbd92bfa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAFFAEEFBD92BFA1,
        GROUP_NAME,
        "count_python_a_za_z0_9_eaffaeefbd92bfa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaffaeefbd92bfa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaffaeefbd92bfa1)]
    fn native_eaffaeefbd92bfa1(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaffaeefbd92bfa1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaffaeefbd92bfa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAFFAEEFBD92BFA1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_eaffaeefbd92bfa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaffaeefbd92bfa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaffaeefbd92bfa1)]
    fn rust_eaffaeefbd92bfa1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaffaeefbd92bfa1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaffaeefbd92bfa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAFFAEEFBD92BFA1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_eaffaeefbd92bfa1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaffaeefbd92bfa1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaffaeefbd92bfa1)]
    fn reference_eaffaeefbd92bfa1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaffaeefbd92bfa1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3a762afb2b1060f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3A762AFB2B1060F,
        GROUP_NAME,
        "count_python_a_za_z0_9_f3a762afb2b1060f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3a762afb2b1060f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3a762afb2b1060f)]
    fn native_f3a762afb2b1060f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3a762afb2b1060f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3a762afb2b1060f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3A762AFB2B1060F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f3a762afb2b1060f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3a762afb2b1060f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3a762afb2b1060f)]
    fn rust_f3a762afb2b1060f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3a762afb2b1060f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3a762afb2b1060f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3A762AFB2B1060F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f3a762afb2b1060f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3a762afb2b1060f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3a762afb2b1060f)]
    fn reference_f3a762afb2b1060f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3a762afb2b1060f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa252d4f481ac322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA252D4F481AC322,
        GROUP_NAME,
        "count_python_a_za_z0_9_fa252d4f481ac322"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa252d4f481ac322)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa252d4f481ac322)]
    fn native_fa252d4f481ac322(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa252d4f481ac322"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa252d4f481ac322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA252D4F481AC322,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fa252d4f481ac322"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa252d4f481ac322)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa252d4f481ac322)]
    fn rust_fa252d4f481ac322(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa252d4f481ac322"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa252d4f481ac322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA252D4F481AC322,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fa252d4f481ac322"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa252d4f481ac322)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa252d4f481ac322)]
    fn reference_fa252d4f481ac322(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa252d4f481ac322"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b307708641ebf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B307708641EBF57,
        GROUP_NAME,
        "count_python_0_9_a_z_1b307708641ebf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b307708641ebf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b307708641ebf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b307708641ebf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b307708641ebf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b307708641ebf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b307708641ebf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b307708641ebf57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b307708641ebf57)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b307708641ebf57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b307708641ebf57)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b307708641ebf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b307708641ebf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b307708641ebf57)]
    fn native_1b307708641ebf57(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b307708641ebf57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b307708641ebf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B307708641EBF57,
        GROUP_NAME,
        "count_rust_0_9_a_z_1b307708641ebf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b307708641ebf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b307708641ebf57)]
    fn rust_1b307708641ebf57(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b307708641ebf57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b307708641ebf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B307708641EBF57,
        GROUP_NAME,
        "count_rust_0_9_a_z_1b307708641ebf57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b307708641ebf57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b307708641ebf57)]
    fn reference_1b307708641ebf57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b307708641ebf57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a1eea1fc3e1f843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A1EEA1FC3E1F843,
        GROUP_NAME,
        "count_python_a_za_z0_9_2a1eea1fc3e1f843"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a1eea1fc3e1f843)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a1eea1fc3e1f843)]
    fn native_2a1eea1fc3e1f843(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a1eea1fc3e1f843"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a1eea1fc3e1f843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A1EEA1FC3E1F843,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2a1eea1fc3e1f843"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a1eea1fc3e1f843)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a1eea1fc3e1f843)]
    fn rust_2a1eea1fc3e1f843(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a1eea1fc3e1f843"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a1eea1fc3e1f843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A1EEA1FC3E1F843,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2a1eea1fc3e1f843"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a1eea1fc3e1f843)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a1eea1fc3e1f843)]
    fn reference_2a1eea1fc3e1f843(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a1eea1fc3e1f843"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2aae45187bdb9327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2AAE45187BDB9327,
        GROUP_NAME,
        "count_python_a_za_z0_9_2aae45187bdb9327"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::space_run(args = (8usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::alternating(args = (10usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2aae45187bdb9327)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2aae45187bdb9327)]
    fn native_2aae45187bdb9327(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2aae45187bdb9327"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2aae45187bdb9327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2AAE45187BDB9327,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2aae45187bdb9327"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2aae45187bdb9327)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2aae45187bdb9327)]
    fn rust_2aae45187bdb9327(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2aae45187bdb9327"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2aae45187bdb9327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AAE45187BDB9327,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2aae45187bdb9327"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2aae45187bdb9327)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2aae45187bdb9327)]
    fn reference_2aae45187bdb9327(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2aae45187bdb9327"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5148d81ca84af861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5148D81CA84AF861,
        GROUP_NAME,
        "count_python_ugo_5148d81ca84af861"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5148d81ca84af861)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5148d81ca84af861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5148d81ca84af861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5148d81ca84af861)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5148d81ca84af861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5148d81ca84af861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5148d81ca84af861)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5148d81ca84af861)]
    #[bench::space_run(args = (8usize), setup = setup_native_5148d81ca84af861)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5148d81ca84af861)]
    #[bench::alternating(args = (10usize), setup = setup_native_5148d81ca84af861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5148d81ca84af861)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5148d81ca84af861)]
    fn native_5148d81ca84af861(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5148d81ca84af861"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5148d81ca84af861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5148D81CA84AF861, GROUP_NAME, "count_rust_ugo_5148d81ca84af861")]
    #[bench::empty(args = (0usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5148d81ca84af861)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5148d81ca84af861)]
    fn rust_5148d81ca84af861(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5148d81ca84af861"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5148d81ca84af861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5148D81CA84AF861,
        GROUP_NAME,
        "count_rust_ugo_5148d81ca84af861"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5148d81ca84af861)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5148d81ca84af861)]
    fn reference_5148d81ca84af861(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5148d81ca84af861"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8353acabc6fc31bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8353ACABC6FC31BC,
        GROUP_NAME,
        "count_python_a_za_z0_9_8353acabc6fc31bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8353acabc6fc31bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8353acabc6fc31bc)]
    fn native_8353acabc6fc31bc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8353acabc6fc31bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8353acabc6fc31bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8353ACABC6FC31BC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8353acabc6fc31bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8353acabc6fc31bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8353acabc6fc31bc)]
    fn rust_8353acabc6fc31bc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8353acabc6fc31bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8353acabc6fc31bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8353ACABC6FC31BC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8353acabc6fc31bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8353acabc6fc31bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8353acabc6fc31bc)]
    fn reference_8353acabc6fc31bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8353acabc6fc31bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98c39877b4d5a41e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98C39877B4D5A41E,
        GROUP_NAME,
        "count_python_a_za_z0_9_98c39877b4d5a41e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::space_run(args = (8usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::alternating(args = (10usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98c39877b4d5a41e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98c39877b4d5a41e)]
    fn native_98c39877b4d5a41e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98c39877b4d5a41e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98c39877b4d5a41e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98C39877B4D5A41E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_98c39877b4d5a41e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98c39877b4d5a41e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98c39877b4d5a41e)]
    fn rust_98c39877b4d5a41e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98c39877b4d5a41e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98c39877b4d5a41e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98C39877B4D5A41E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_98c39877b4d5a41e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98c39877b4d5a41e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98c39877b4d5a41e)]
    fn reference_98c39877b4d5a41e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98c39877b4d5a41e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fd1ca16d752b44d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FD1CA16D752B44D,
        GROUP_NAME,
        "count_python_a_za_z0_9_9fd1ca16d752b44d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fd1ca16d752b44d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fd1ca16d752b44d)]
    fn native_9fd1ca16d752b44d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fd1ca16d752b44d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fd1ca16d752b44d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FD1CA16D752B44D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9fd1ca16d752b44d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fd1ca16d752b44d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fd1ca16d752b44d)]
    fn rust_9fd1ca16d752b44d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fd1ca16d752b44d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fd1ca16d752b44d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FD1CA16D752B44D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9fd1ca16d752b44d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fd1ca16d752b44d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fd1ca16d752b44d)]
    fn reference_9fd1ca16d752b44d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fd1ca16d752b44d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b48dc1a0e7fa21b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B48DC1A0E7FA21B5,
        GROUP_NAME,
        "count_python_0_9a_za_z_b48dc1a0e7fa21b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b48dc1a0e7fa21b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b48dc1a0e7fa21b5)]
    fn native_b48dc1a0e7fa21b5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b48dc1a0e7fa21b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b48dc1a0e7fa21b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B48DC1A0E7FA21B5,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b48dc1a0e7fa21b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b48dc1a0e7fa21b5)]
    fn rust_b48dc1a0e7fa21b5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b48dc1a0e7fa21b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b48dc1a0e7fa21b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B48DC1A0E7FA21B5,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b48dc1a0e7fa21b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b48dc1a0e7fa21b5)]
    fn reference_b48dc1a0e7fa21b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b48dc1a0e7fa21b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b512c3ba46c1833e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B512C3BA46C1833E,
        GROUP_NAME,
        "count_python_a_za_z0_9_b512c3ba46c1833e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b512c3ba46c1833e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b512c3ba46c1833e)]
    fn native_b512c3ba46c1833e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b512c3ba46c1833e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b512c3ba46c1833e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B512C3BA46C1833E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b512c3ba46c1833e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b512c3ba46c1833e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b512c3ba46c1833e)]
    fn rust_b512c3ba46c1833e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b512c3ba46c1833e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b512c3ba46c1833e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B512C3BA46C1833E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b512c3ba46c1833e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b512c3ba46c1833e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b512c3ba46c1833e)]
    fn reference_b512c3ba46c1833e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b512c3ba46c1833e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc498946cb4bbb99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC498946CB4BBB99,
        GROUP_NAME,
        "count_python_a_z0_9_bc498946cb4bbb99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc498946cb4bbb99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc498946cb4bbb99)]
    fn native_bc498946cb4bbb99(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc498946cb4bbb99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc498946cb4bbb99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC498946CB4BBB99,
        GROUP_NAME,
        "count_rust_a_z0_9_bc498946cb4bbb99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc498946cb4bbb99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc498946cb4bbb99)]
    fn rust_bc498946cb4bbb99(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc498946cb4bbb99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc498946cb4bbb99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC498946CB4BBB99,
        GROUP_NAME,
        "count_rust_a_z0_9_bc498946cb4bbb99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc498946cb4bbb99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc498946cb4bbb99)]
    fn reference_bc498946cb4bbb99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc498946cb4bbb99"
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
                criterion::BenchmarkId::new(NATIVE_CADBC7B35ADA5F47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cadbc7b35ada5f47(regime);
                    bencher.iter(|| native_cadbc7b35ada5f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CADBC7B35ADA5F47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cadbc7b35ada5f47(regime);
                    bencher.iter(|| rust_cadbc7b35ada5f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CADBC7B35ADA5F47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cadbc7b35ada5f47(regime);
                    bencher.iter(|| reference_cadbc7b35ada5f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F75D07335B3B69F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f75d07335b3b69f(regime);
                    bencher.iter(|| rust_6f75d07335b3b69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F75D07335B3B69F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f75d07335b3b69f(regime);
                    bencher.iter(|| reference_6f75d07335b3b69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3B1298594C41A7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3b1298594c41a7e(regime);
                    bencher.iter(|| native_a3b1298594c41a7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3B1298594C41A7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3b1298594c41a7e(regime);
                    bencher.iter(|| rust_a3b1298594c41a7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3B1298594C41A7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3b1298594c41a7e(regime);
                    bencher.iter(|| reference_a3b1298594c41a7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B8677681D9E0160.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b8677681d9e0160(regime);
                    bencher.iter(|| native_9b8677681d9e0160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B8677681D9E0160.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b8677681d9e0160(regime);
                    bencher.iter(|| rust_9b8677681d9e0160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B8677681D9E0160.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b8677681d9e0160(regime);
                    bencher.iter(|| reference_9b8677681d9e0160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BF644FD297A8C44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bf644fd297a8c44(regime);
                    bencher.iter(|| native_1bf644fd297a8c44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BF644FD297A8C44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bf644fd297a8c44(regime);
                    bencher.iter(|| rust_1bf644fd297a8c44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BF644FD297A8C44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bf644fd297a8c44(regime);
                    bencher.iter(|| reference_1bf644fd297a8c44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91426CF1F0B64F21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91426cf1f0b64f21(regime);
                    bencher.iter(|| native_91426cf1f0b64f21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91426CF1F0B64F21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91426cf1f0b64f21(regime);
                    bencher.iter(|| rust_91426cf1f0b64f21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91426CF1F0B64F21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91426cf1f0b64f21(regime);
                    bencher.iter(|| reference_91426cf1f0b64f21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A19429CBC76A0E9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a19429cbc76a0e9b(regime);
                    bencher.iter(|| native_a19429cbc76a0e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A19429CBC76A0E9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a19429cbc76a0e9b(regime);
                    bencher.iter(|| rust_a19429cbc76a0e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A19429CBC76A0E9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a19429cbc76a0e9b(regime);
                    bencher.iter(|| reference_a19429cbc76a0e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2F939B4F7E9E917.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2f939b4f7e9e917(regime);
                    bencher.iter(|| native_b2f939b4f7e9e917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2F939B4F7E9E917.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2f939b4f7e9e917(regime);
                    bencher.iter(|| rust_b2f939b4f7e9e917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2F939B4F7E9E917.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2f939b4f7e9e917(regime);
                    bencher.iter(|| reference_b2f939b4f7e9e917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38496BB52A95C26A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38496bb52a95c26a(regime);
                    bencher.iter(|| native_38496bb52a95c26a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38496BB52A95C26A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38496bb52a95c26a(regime);
                    bencher.iter(|| rust_38496bb52a95c26a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38496BB52A95C26A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38496bb52a95c26a(regime);
                    bencher.iter(|| reference_38496bb52a95c26a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_580A92E3625E7B40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_580a92e3625e7b40(regime);
                    bencher.iter(|| native_580a92e3625e7b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_580A92E3625E7B40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_580a92e3625e7b40(regime);
                    bencher.iter(|| rust_580a92e3625e7b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_580A92E3625E7B40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_580a92e3625e7b40(regime);
                    bencher.iter(|| reference_580a92e3625e7b40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0713DAF3B90F609C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0713daf3b90f609c(regime);
                    bencher.iter(|| native_0713daf3b90f609c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0713DAF3B90F609C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0713daf3b90f609c(regime);
                    bencher.iter(|| rust_0713daf3b90f609c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0713DAF3B90F609C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0713daf3b90f609c(regime);
                    bencher.iter(|| reference_0713daf3b90f609c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0894A8F1D5C54D88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0894a8f1d5c54d88(regime);
                    bencher.iter(|| native_0894a8f1d5c54d88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0894A8F1D5C54D88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0894a8f1d5c54d88(regime);
                    bencher.iter(|| rust_0894a8f1d5c54d88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0894A8F1D5C54D88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0894a8f1d5c54d88(regime);
                    bencher.iter(|| reference_0894a8f1d5c54d88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45CEB92A60189C63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45ceb92a60189c63(regime);
                    bencher.iter(|| native_45ceb92a60189c63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45CEB92A60189C63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45ceb92a60189c63(regime);
                    bencher.iter(|| rust_45ceb92a60189c63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45CEB92A60189C63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45ceb92a60189c63(regime);
                    bencher.iter(|| reference_45ceb92a60189c63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_762753859FA50DCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_762753859fa50dcb(regime);
                    bencher.iter(|| native_762753859fa50dcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_762753859FA50DCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_762753859fa50dcb(regime);
                    bencher.iter(|| rust_762753859fa50dcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_762753859FA50DCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_762753859fa50dcb(regime);
                    bencher.iter(|| reference_762753859fa50dcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91058BDF95553522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91058bdf95553522(regime);
                    bencher.iter(|| native_91058bdf95553522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91058BDF95553522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91058bdf95553522(regime);
                    bencher.iter(|| rust_91058bdf95553522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91058BDF95553522.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91058bdf95553522(regime);
                    bencher.iter(|| reference_91058bdf95553522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C31F08A12F21BFB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c31f08a12f21bfb2(regime);
                    bencher.iter(|| native_c31f08a12f21bfb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C31F08A12F21BFB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c31f08a12f21bfb2(regime);
                    bencher.iter(|| rust_c31f08a12f21bfb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C31F08A12F21BFB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c31f08a12f21bfb2(regime);
                    bencher.iter(|| reference_c31f08a12f21bfb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7000AFFB6B75E61A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7000affb6b75e61a(regime);
                    bencher.iter(|| rust_7000affb6b75e61a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7000AFFB6B75E61A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7000affb6b75e61a(regime);
                    bencher.iter(|| reference_7000affb6b75e61a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9504CAE24C3A2CC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9504cae24c3a2cc2(regime);
                    bencher.iter(|| native_9504cae24c3a2cc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9504CAE24C3A2CC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9504cae24c3a2cc2(regime);
                    bencher.iter(|| rust_9504cae24c3a2cc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9504CAE24C3A2CC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9504cae24c3a2cc2(regime);
                    bencher.iter(|| reference_9504cae24c3a2cc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BECE36C601F52D16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bece36c601f52d16(regime);
                    bencher.iter(|| native_bece36c601f52d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BECE36C601F52D16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bece36c601f52d16(regime);
                    bencher.iter(|| rust_bece36c601f52d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BECE36C601F52D16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bece36c601f52d16(regime);
                    bencher.iter(|| reference_bece36c601f52d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAFFAEEFBD92BFA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaffaeefbd92bfa1(regime);
                    bencher.iter(|| native_eaffaeefbd92bfa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAFFAEEFBD92BFA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaffaeefbd92bfa1(regime);
                    bencher.iter(|| rust_eaffaeefbd92bfa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAFFAEEFBD92BFA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaffaeefbd92bfa1(regime);
                    bencher.iter(|| reference_eaffaeefbd92bfa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3A762AFB2B1060F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3a762afb2b1060f(regime);
                    bencher.iter(|| native_f3a762afb2b1060f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3A762AFB2B1060F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3a762afb2b1060f(regime);
                    bencher.iter(|| rust_f3a762afb2b1060f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3A762AFB2B1060F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3a762afb2b1060f(regime);
                    bencher.iter(|| reference_f3a762afb2b1060f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA252D4F481AC322.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa252d4f481ac322(regime);
                    bencher.iter(|| native_fa252d4f481ac322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA252D4F481AC322.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa252d4f481ac322(regime);
                    bencher.iter(|| rust_fa252d4f481ac322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA252D4F481AC322.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa252d4f481ac322(regime);
                    bencher.iter(|| reference_fa252d4f481ac322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B307708641EBF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b307708641ebf57(regime);
                    bencher.iter(|| native_1b307708641ebf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B307708641EBF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b307708641ebf57(regime);
                    bencher.iter(|| rust_1b307708641ebf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B307708641EBF57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b307708641ebf57(regime);
                    bencher.iter(|| reference_1b307708641ebf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A1EEA1FC3E1F843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a1eea1fc3e1f843(regime);
                    bencher.iter(|| native_2a1eea1fc3e1f843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A1EEA1FC3E1F843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a1eea1fc3e1f843(regime);
                    bencher.iter(|| rust_2a1eea1fc3e1f843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A1EEA1FC3E1F843.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a1eea1fc3e1f843(regime);
                    bencher.iter(|| reference_2a1eea1fc3e1f843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2AAE45187BDB9327.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2aae45187bdb9327(regime);
                    bencher.iter(|| native_2aae45187bdb9327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AAE45187BDB9327.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2aae45187bdb9327(regime);
                    bencher.iter(|| rust_2aae45187bdb9327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AAE45187BDB9327.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2aae45187bdb9327(regime);
                    bencher.iter(|| reference_2aae45187bdb9327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5148D81CA84AF861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5148d81ca84af861(regime);
                    bencher.iter(|| native_5148d81ca84af861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5148D81CA84AF861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5148d81ca84af861(regime);
                    bencher.iter(|| rust_5148d81ca84af861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5148D81CA84AF861.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5148d81ca84af861(regime);
                    bencher.iter(|| reference_5148d81ca84af861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8353ACABC6FC31BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8353acabc6fc31bc(regime);
                    bencher.iter(|| native_8353acabc6fc31bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8353ACABC6FC31BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8353acabc6fc31bc(regime);
                    bencher.iter(|| rust_8353acabc6fc31bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8353ACABC6FC31BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8353acabc6fc31bc(regime);
                    bencher.iter(|| reference_8353acabc6fc31bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98C39877B4D5A41E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98c39877b4d5a41e(regime);
                    bencher.iter(|| native_98c39877b4d5a41e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98C39877B4D5A41E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98c39877b4d5a41e(regime);
                    bencher.iter(|| rust_98c39877b4d5a41e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98C39877B4D5A41E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98c39877b4d5a41e(regime);
                    bencher.iter(|| reference_98c39877b4d5a41e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FD1CA16D752B44D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fd1ca16d752b44d(regime);
                    bencher.iter(|| native_9fd1ca16d752b44d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FD1CA16D752B44D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fd1ca16d752b44d(regime);
                    bencher.iter(|| rust_9fd1ca16d752b44d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FD1CA16D752B44D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fd1ca16d752b44d(regime);
                    bencher.iter(|| reference_9fd1ca16d752b44d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B48DC1A0E7FA21B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b48dc1a0e7fa21b5(regime);
                    bencher.iter(|| native_b48dc1a0e7fa21b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B48DC1A0E7FA21B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b48dc1a0e7fa21b5(regime);
                    bencher.iter(|| rust_b48dc1a0e7fa21b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B48DC1A0E7FA21B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b48dc1a0e7fa21b5(regime);
                    bencher.iter(|| reference_b48dc1a0e7fa21b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B512C3BA46C1833E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b512c3ba46c1833e(regime);
                    bencher.iter(|| native_b512c3ba46c1833e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B512C3BA46C1833E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b512c3ba46c1833e(regime);
                    bencher.iter(|| rust_b512c3ba46c1833e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B512C3BA46C1833E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b512c3ba46c1833e(regime);
                    bencher.iter(|| reference_b512c3ba46c1833e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC498946CB4BBB99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc498946cb4bbb99(regime);
                    bencher.iter(|| native_bc498946cb4bbb99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC498946CB4BBB99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc498946cb4bbb99(regime);
                    bencher.iter(|| rust_bc498946cb4bbb99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC498946CB4BBB99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc498946cb4bbb99(regime);
                    bencher.iter(|| reference_bc498946cb4bbb99(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CADBC7B35ADA5F47 , RUST_CADBC7B35ADA5F47 , REFERENCE_CADBC7B35ADA5F47 , RUST_6F75D07335B3B69F , REFERENCE_6F75D07335B3B69F , NATIVE_A3B1298594C41A7E , RUST_A3B1298594C41A7E , REFERENCE_A3B1298594C41A7E , NATIVE_9B8677681D9E0160 , RUST_9B8677681D9E0160 , REFERENCE_9B8677681D9E0160 , NATIVE_1BF644FD297A8C44 , RUST_1BF644FD297A8C44 , REFERENCE_1BF644FD297A8C44 , NATIVE_91426CF1F0B64F21 , RUST_91426CF1F0B64F21 , REFERENCE_91426CF1F0B64F21 , NATIVE_A19429CBC76A0E9B , RUST_A19429CBC76A0E9B , REFERENCE_A19429CBC76A0E9B , NATIVE_B2F939B4F7E9E917 , RUST_B2F939B4F7E9E917 , REFERENCE_B2F939B4F7E9E917 , NATIVE_38496BB52A95C26A , RUST_38496BB52A95C26A , REFERENCE_38496BB52A95C26A , NATIVE_580A92E3625E7B40 , RUST_580A92E3625E7B40 , REFERENCE_580A92E3625E7B40 , NATIVE_0713DAF3B90F609C , RUST_0713DAF3B90F609C , REFERENCE_0713DAF3B90F609C , NATIVE_0894A8F1D5C54D88 , RUST_0894A8F1D5C54D88 , REFERENCE_0894A8F1D5C54D88 , NATIVE_45CEB92A60189C63 , RUST_45CEB92A60189C63 , REFERENCE_45CEB92A60189C63 , NATIVE_762753859FA50DCB , RUST_762753859FA50DCB , REFERENCE_762753859FA50DCB , NATIVE_91058BDF95553522 , RUST_91058BDF95553522 , REFERENCE_91058BDF95553522 , NATIVE_C31F08A12F21BFB2 , RUST_C31F08A12F21BFB2 , REFERENCE_C31F08A12F21BFB2 , RUST_7000AFFB6B75E61A , REFERENCE_7000AFFB6B75E61A , NATIVE_9504CAE24C3A2CC2 , RUST_9504CAE24C3A2CC2 , REFERENCE_9504CAE24C3A2CC2 , NATIVE_BECE36C601F52D16 , RUST_BECE36C601F52D16 , REFERENCE_BECE36C601F52D16 , NATIVE_EAFFAEEFBD92BFA1 , RUST_EAFFAEEFBD92BFA1 , REFERENCE_EAFFAEEFBD92BFA1 , NATIVE_F3A762AFB2B1060F , RUST_F3A762AFB2B1060F , REFERENCE_F3A762AFB2B1060F , NATIVE_FA252D4F481AC322 , RUST_FA252D4F481AC322 , REFERENCE_FA252D4F481AC322 , NATIVE_1B307708641EBF57 , RUST_1B307708641EBF57 , REFERENCE_1B307708641EBF57 , NATIVE_2A1EEA1FC3E1F843 , RUST_2A1EEA1FC3E1F843 , REFERENCE_2A1EEA1FC3E1F843 , NATIVE_2AAE45187BDB9327 , RUST_2AAE45187BDB9327 , REFERENCE_2AAE45187BDB9327 , NATIVE_5148D81CA84AF861 , RUST_5148D81CA84AF861 , REFERENCE_5148D81CA84AF861 , NATIVE_8353ACABC6FC31BC , RUST_8353ACABC6FC31BC , REFERENCE_8353ACABC6FC31BC , NATIVE_98C39877B4D5A41E , RUST_98C39877B4D5A41E , REFERENCE_98C39877B4D5A41E , NATIVE_9FD1CA16D752B44D , RUST_9FD1CA16D752B44D , REFERENCE_9FD1CA16D752B44D , NATIVE_B48DC1A0E7FA21B5 , RUST_B48DC1A0E7FA21B5 , REFERENCE_B48DC1A0E7FA21B5 , NATIVE_B512C3BA46C1833E , RUST_B512C3BA46C1833E , REFERENCE_B512C3BA46C1833E , NATIVE_BC498946CB4BBB99 , RUST_BC498946CB4BBB99 , REFERENCE_BC498946CB4BBB99] , } , } ,);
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
