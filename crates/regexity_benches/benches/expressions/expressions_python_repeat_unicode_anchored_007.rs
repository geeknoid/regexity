//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_007";
regexity::regex!(
    Native0,
    "^CHECK *\\((.+)\\)( NO INHERIT)?( NOT VALID)?$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^CHECK *\\((.+)\\)( NO INHERIT)?( NOT VALID)?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^default[^_0-9A-Za-z].*$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^default[^_0-9A-Za-z].*$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^###\\s--\\(no-\\)([A-Za-z0-9][A-Za-z0-9-_]+)([,\\s]+.*)",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^###\\s--\\(no-\\)([A-Za-z0-9][A-Za-z0-9-_]+)([,\\s]+.*)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^###\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([\\s,]+.*)",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^###\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([\\s,]+.*)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^,\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([\\s,]*.*)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^,\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([\\s,]*.*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^###\\s-[A-Za-z0-9],\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([,\\s]+.*)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^###\\s-[A-Za-z0-9],\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([,\\s]+.*)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?m)^\\s{5,}", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?m)^\\s{5,}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?m)^__version__ = \"(\\d+\\.\\d+\\.\\d+)\"$",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?m)^__version__ = \"(\\d+\\.\\d+\\.\\d+)\"$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\b[a-z][\\w$]*\\b", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\b[a-z][\\w$]*\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\b\\d{9,12}\\b", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\b\\d{9,12}\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\bticket-(\\d+)\\b", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\bticket-(\\d+)\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\bP\\(([^#)]+)#([a-z]+)\\)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\bP\\(([^#)]+)#([a-z]+)\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\bM\\(([^)]+)\\)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\bM\\(([^)]+)\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\bB\\(([^)]+)\\)", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\bB\\(([^)]+)\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\bU\\(([^)]+)\\)", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\bU\\(([^)]+)\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\bC\\(([^)]+)\\)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\bC\\(([^)]+)\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\bI\\(([^)]+)\\)", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\bI\\(([^)]+)\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\bL\\(([^)]+), *([^)]+)\\)", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\bL\\(([^)]+), *([^)]+)\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\bR\\(([^)]+), *([^)]+)\\)", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\bR\\(([^)]+), *([^)]+)\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\b0[3-9]\\d{8}\\b", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\b0[3-9]\\d{8}\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\bticket-\\d+\\b", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\bticket-\\d+\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\bg-\\d{1,3}-\\d{1,4}\\b", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\bg-\\d{1,3}-\\d{1,4}\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\bgate:\\s*([A-Za-z_][A-Za-z0-9_]*)",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\bgate:\\s*([A-Za-z_][A-Za-z0-9_]*)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\bcustomer_id\\s*[:=]\\s*['\\\"]?\\*",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\bcustomer_id\\s*[:=]\\s*['\\\"]?\\*",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\bkind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\bkind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\bselected_int_kind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\bselected_int_kind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\b_sql_constraints\\s*=\\s*\\[([^\\]]+)]",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\b_sql_constraints\\s*=\\s*\\[([^\\]]+)]",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\b10\\^\\{[+-]?\\d{1,4}\\}", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\b10\\^\\{[+-]?\\d{1,4}\\}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\bpy(?:thon)?([23])\\.(\\d+)\\b",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\bpy(?:thon)?([23])\\.(\\d+)\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\s+(\"(?:\\\\\\d\\d\\d)*\")},$",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\s+(\"(?:\\\\\\d\\d\\d)*\")},$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\s+(\\d+)$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\s+(\\d+)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\s+(\\d+),$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\s+(\\d+),$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10686usize,
        id: "86c2fa53613a4981",
        pattern: "^CHECK *\\((.+)\\)( NO INHERIT)?( NOT VALID)?$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L5630",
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
        index: 12464usize,
        id: "4648603df30afe2f",
        pattern: "^default[^_0-9A-Za-z].*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L53",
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
        index: 14933usize,
        id: "c6732ce537097a71",
        pattern: "^###\\s--\\(no-\\)([A-Za-z0-9][A-Za-z0-9-_]+)([,\\s]+.*)",
        engine: "Python re",
        url: "https://github.com/rigaya/QSVEnc/blob/da8ab9572f8b53b7f0b8f29fc5b6a0ec778db70c/check_options.py#L14",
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
        index: 14931usize,
        id: "d561fa7d184b6ce6",
        pattern: "^###\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([\\s,]+.*)",
        engine: "Python re",
        url: "https://github.com/rigaya/QSVEnc/blob/da8ab9572f8b53b7f0b8f29fc5b6a0ec778db70c/check_options.py#L12",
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
        index: 14934usize,
        id: "0153a15ee9abfe52",
        pattern: "^,\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([\\s,]*.*)",
        engine: "Python re",
        url: "https://github.com/rigaya/QSVEnc/blob/da8ab9572f8b53b7f0b8f29fc5b6a0ec778db70c/check_options.py#L15",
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
        index: 14932usize,
        id: "a33cefe02355f850",
        pattern: "^###\\s-[A-Za-z0-9],\\s--([A-Za-z0-9][A-Za-z0-9-_]+)([,\\s]+.*)",
        engine: "Python re",
        url: "https://github.com/rigaya/QSVEnc/blob/da8ab9572f8b53b7f0b8f29fc5b6a0ec778db70c/check_options.py#L13",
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
        index: 1693usize,
        id: "ce46df45ec60eafe",
        pattern: "(?m)^\\s{5,}",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_readme.py#L44",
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
        index: 1694usize,
        id: "a3bbf34baeede4cf",
        pattern: "(?m)^__version__ = \"(\\d+\\.\\d+\\.\\d+)\"$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/prepare_release.py#L10",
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
        index: 7838usize,
        id: "f55a7b51a69d1f9a",
        pattern: "\\b[a-z][\\w$]*\\b",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2351",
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
        index: 15575usize,
        id: "2fe02d8cba20b403",
        pattern: "\\b\\d{9,12}\\b",
        engine: "Python re",
        url: "https://github.com/Do-Phan/local-ai-assistant-personal/blob/f74434f7f259119c2e86a8d830c890114720d3e6/backend/rag/preprocessor.py#L107",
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
        index: 7993usize,
        id: "28617e02d341d2a8",
        pattern: "\\bticket-(\\d+)\\b",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L176",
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
        index: 7794usize,
        id: "2468eb653006447b",
        pattern: "\\bP\\(([^#)]+)#([a-z]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L459",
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
        index: 7789usize,
        id: "2248c76a00529882",
        pattern: "\\bM\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L458",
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
        index: 7762usize,
        id: "54cc4b67d634c409",
        pattern: "\\bB\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L457",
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
        index: 7812usize,
        id: "b61ccc36a48502ea",
        pattern: "\\bU\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L461",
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
        index: 7766usize,
        id: "e3b024b7c3bab800",
        pattern: "\\bC\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L463",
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
        index: 7782usize,
        id: "efdbf7ad75980c8e",
        pattern: "\\bI\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L456",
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
        index: 7786usize,
        id: "50cf3721d968d93a",
        pattern: "\\bL\\(([^)]+), *([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L460",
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
        index: 7798usize,
        id: "c5f9eb19b1ec3bb0",
        pattern: "\\bR\\(([^)]+), *([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L462",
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
        index: 15576usize,
        id: "1d2da93287df8400",
        pattern: "\\b0[3-9]\\d{8}\\b",
        engine: "Python re",
        url: "https://github.com/Do-Phan/local-ai-assistant-personal/blob/f74434f7f259119c2e86a8d830c890114720d3e6/backend/rag/preprocessor.py#L108",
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
        index: 7994usize,
        id: "5dde093fd3902495",
        pattern: "\\bticket-\\d+\\b",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L229",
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
        index: 15120usize,
        id: "35744bcdc72c38a9",
        pattern: "\\bg-\\d{1,3}-\\d{1,4}\\b",
        engine: "Python re",
        url: "https://github.com/zkysar1/Claude-Mind/blob/16b067b1a64692c46c62d6e368d469e84dad1444/core/scripts/drain-encode-probe.py#L69",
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
        index: 15123usize,
        id: "09f8b94266a99a5e",
        pattern: "\\bgate:\\s*([A-Za-z_][A-Za-z0-9_]*)",
        engine: "Python re",
        url: "https://github.com/robford-brookai/pulse/blob/148d467d8582d92849fff2a1c44ba03fc90ba2b3/scripts/workflow.py#L40",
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
        index: 15591usize,
        id: "ee517eb7abb8e750",
        pattern: "\\bcustomer_id\\s*[:=]\\s*['\\\"]?\\*",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L38",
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
        index: 7927usize,
        id: "626e811770b0f0f0",
        pattern: "\\bkind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2459",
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
        index: 7972usize,
        id: "d0b3d7d90bf8dd2e",
        pattern: "\\bselected_int_kind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2460",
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
        index: 15104usize,
        id: "d1654aab124cbfdf",
        pattern: "\\b_sql_constraints\\s*=\\s*\\[([^\\]]+)]",
        engine: "Python re",
        url: "https://github.com/ShoaibKhanJadoon/odoo_tutorials/blob/3ebd48f157b8898c779db051155bc6ba0747ed72/odoo/upgrade_code/18.1-00-sql-constraint.py#L15",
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
        index: 15063usize,
        id: "cc323e4624638206",
        pattern: "\\b10\\^\\{[+-]?\\d{1,4}\\}",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/tools/audit/audit_math_pdf.py#L53",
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
        index: 7963usize,
        id: "4d84c501e2d06ac4",
        pattern: "\\bpy(?:thon)?([23])\\.(\\d+)\\b",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/interactiveshell.py#L1012",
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
        index: 8294usize,
        id: "93c376000a2506b9",
        pattern: "\\s+(\"(?:\\\\\\d\\d\\d)*\")},$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L183",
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
        index: 8301usize,
        id: "6e5e72e3e31f05ad",
        pattern: "\\s+(\\d+)$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L234",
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
        index: 8302usize,
        id: "a967d23aed9fbb43",
        pattern: "\\s+(\\d+),$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L222",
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
    fn setup_native_86c2fa53613a4981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86C2FA53613A4981,
        GROUP_NAME,
        "count_python_check_no_inherit_not_86c2fa53613a4981"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::space_run(args = (8usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::alternating(args = (10usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86c2fa53613a4981)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86c2fa53613a4981)]
    fn native_86c2fa53613a4981(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86c2fa53613a4981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86c2fa53613a4981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86C2FA53613A4981,
        GROUP_NAME,
        "count_rust_check_no_inherit_not_86c2fa53613a4981"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86c2fa53613a4981)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86c2fa53613a4981)]
    fn rust_86c2fa53613a4981(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86c2fa53613a4981"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86c2fa53613a4981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86C2FA53613A4981,
        GROUP_NAME,
        "count_rust_check_no_inherit_not_86c2fa53613a4981"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86c2fa53613a4981)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86c2fa53613a4981)]
    fn reference_86c2fa53613a4981(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86c2fa53613a4981"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4648603df30afe2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4648603DF30AFE2F,
        GROUP_NAME,
        "count_python_default_0_9a_za_4648603df30afe2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4648603df30afe2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4648603df30afe2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4648603df30afe2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4648603df30afe2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4648603df30afe2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4648603df30afe2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4648603df30afe2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4648603df30afe2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4648603df30afe2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4648603df30afe2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4648603df30afe2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4648603df30afe2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4648603df30afe2f)]
    fn native_4648603df30afe2f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4648603df30afe2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4648603df30afe2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4648603DF30AFE2F,
        GROUP_NAME,
        "count_rust_default_0_9a_za_4648603df30afe2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4648603df30afe2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4648603df30afe2f)]
    fn rust_4648603df30afe2f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4648603df30afe2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4648603df30afe2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4648603DF30AFE2F,
        GROUP_NAME,
        "count_rust_default_0_9a_za_4648603df30afe2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4648603df30afe2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4648603df30afe2f)]
    fn reference_4648603df30afe2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4648603df30afe2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6732ce537097a71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6732CE537097A71,
        GROUP_NAME,
        "count_python_s_no_a_za_c6732ce537097a71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6732ce537097a71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6732ce537097a71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6732ce537097a71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6732ce537097a71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6732ce537097a71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6732ce537097a71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6732ce537097a71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6732ce537097a71)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6732ce537097a71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6732ce537097a71)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6732ce537097a71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6732ce537097a71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6732ce537097a71)]
    fn native_c6732ce537097a71(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6732ce537097a71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6732ce537097a71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6732CE537097A71,
        GROUP_NAME,
        "count_rust_s_no_a_za_c6732ce537097a71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6732ce537097a71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6732ce537097a71)]
    fn rust_c6732ce537097a71(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6732ce537097a71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6732ce537097a71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6732CE537097A71,
        GROUP_NAME,
        "count_rust_s_no_a_za_c6732ce537097a71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6732ce537097a71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6732ce537097a71)]
    fn reference_c6732ce537097a71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6732ce537097a71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d561fa7d184b6ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D561FA7D184B6CE6,
        GROUP_NAME,
        "count_python_s_a_za_z0_d561fa7d184b6ce6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d561fa7d184b6ce6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d561fa7d184b6ce6)]
    fn native_d561fa7d184b6ce6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d561fa7d184b6ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d561fa7d184b6ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D561FA7D184B6CE6,
        GROUP_NAME,
        "count_rust_s_a_za_z0_d561fa7d184b6ce6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d561fa7d184b6ce6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d561fa7d184b6ce6)]
    fn rust_d561fa7d184b6ce6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d561fa7d184b6ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d561fa7d184b6ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D561FA7D184B6CE6,
        GROUP_NAME,
        "count_rust_s_a_za_z0_d561fa7d184b6ce6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d561fa7d184b6ce6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d561fa7d184b6ce6)]
    fn reference_d561fa7d184b6ce6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d561fa7d184b6ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0153a15ee9abfe52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0153A15EE9ABFE52,
        GROUP_NAME,
        "count_python_s_a_za_z0_0153a15ee9abfe52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::space_run(args = (8usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::alternating(args = (10usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0153a15ee9abfe52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0153a15ee9abfe52)]
    fn native_0153a15ee9abfe52(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0153a15ee9abfe52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0153a15ee9abfe52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0153A15EE9ABFE52,
        GROUP_NAME,
        "count_rust_s_a_za_z0_0153a15ee9abfe52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0153a15ee9abfe52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0153a15ee9abfe52)]
    fn rust_0153a15ee9abfe52(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0153a15ee9abfe52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0153a15ee9abfe52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0153A15EE9ABFE52,
        GROUP_NAME,
        "count_rust_s_a_za_z0_0153a15ee9abfe52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0153a15ee9abfe52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0153a15ee9abfe52)]
    fn reference_0153a15ee9abfe52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0153a15ee9abfe52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a33cefe02355f850(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A33CEFE02355F850,
        GROUP_NAME,
        "count_python_s_a_za_z0_a33cefe02355f850"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a33cefe02355f850)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a33cefe02355f850)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a33cefe02355f850)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a33cefe02355f850)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a33cefe02355f850)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a33cefe02355f850)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a33cefe02355f850)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a33cefe02355f850)]
    #[bench::space_run(args = (8usize), setup = setup_native_a33cefe02355f850)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a33cefe02355f850)]
    #[bench::alternating(args = (10usize), setup = setup_native_a33cefe02355f850)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a33cefe02355f850)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a33cefe02355f850)]
    fn native_a33cefe02355f850(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a33cefe02355f850"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a33cefe02355f850(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A33CEFE02355F850,
        GROUP_NAME,
        "count_rust_s_a_za_z0_a33cefe02355f850"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a33cefe02355f850)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a33cefe02355f850)]
    fn rust_a33cefe02355f850(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a33cefe02355f850"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a33cefe02355f850(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A33CEFE02355F850,
        GROUP_NAME,
        "count_rust_s_a_za_z0_a33cefe02355f850"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a33cefe02355f850)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a33cefe02355f850)]
    fn reference_a33cefe02355f850(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a33cefe02355f850"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce46df45ec60eafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE46DF45EC60EAFE,
        GROUP_NAME,
        "count_python_m_s_5_ce46df45ec60eafe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce46df45ec60eafe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce46df45ec60eafe)]
    fn native_ce46df45ec60eafe(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce46df45ec60eafe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce46df45ec60eafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CE46DF45EC60EAFE, GROUP_NAME, "count_rust_m_s_5_ce46df45ec60eafe")]
    #[bench::empty(args = (0usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce46df45ec60eafe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce46df45ec60eafe)]
    fn rust_ce46df45ec60eafe(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce46df45ec60eafe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce46df45ec60eafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE46DF45EC60EAFE,
        GROUP_NAME,
        "count_rust_m_s_5_ce46df45ec60eafe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce46df45ec60eafe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce46df45ec60eafe)]
    fn reference_ce46df45ec60eafe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce46df45ec60eafe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3bbf34baeede4cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3BBF34BAEEDE4CF,
        GROUP_NAME,
        "count_python_m_version_d_d_a3bbf34baeede4cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3bbf34baeede4cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3bbf34baeede4cf)]
    fn native_a3bbf34baeede4cf(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3bbf34baeede4cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3bbf34baeede4cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3BBF34BAEEDE4CF,
        GROUP_NAME,
        "count_rust_m_version_d_d_a3bbf34baeede4cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3bbf34baeede4cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3bbf34baeede4cf)]
    fn rust_a3bbf34baeede4cf(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3bbf34baeede4cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3bbf34baeede4cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3BBF34BAEEDE4CF,
        GROUP_NAME,
        "count_rust_m_version_d_d_a3bbf34baeede4cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3bbf34baeede4cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3bbf34baeede4cf)]
    fn reference_a3bbf34baeede4cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3bbf34baeede4cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f55a7b51a69d1f9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F55A7B51A69D1F9A,
        GROUP_NAME,
        "count_python_b_a_z_w_f55a7b51a69d1f9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f55a7b51a69d1f9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f55a7b51a69d1f9a)]
    fn native_f55a7b51a69d1f9a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f55a7b51a69d1f9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f55a7b51a69d1f9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F55A7B51A69D1F9A,
        GROUP_NAME,
        "count_rust_b_a_z_w_f55a7b51a69d1f9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f55a7b51a69d1f9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f55a7b51a69d1f9a)]
    fn rust_f55a7b51a69d1f9a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f55a7b51a69d1f9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f55a7b51a69d1f9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F55A7B51A69D1F9A,
        GROUP_NAME,
        "count_rust_b_a_z_w_f55a7b51a69d1f9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f55a7b51a69d1f9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f55a7b51a69d1f9a)]
    fn reference_f55a7b51a69d1f9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f55a7b51a69d1f9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2fe02d8cba20b403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FE02D8CBA20B403,
        GROUP_NAME,
        "count_python_b_d_9_12_2fe02d8cba20b403"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fe02d8cba20b403)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fe02d8cba20b403)]
    fn native_2fe02d8cba20b403(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fe02d8cba20b403"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fe02d8cba20b403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FE02D8CBA20B403,
        GROUP_NAME,
        "count_rust_b_d_9_12_2fe02d8cba20b403"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fe02d8cba20b403)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fe02d8cba20b403)]
    fn rust_2fe02d8cba20b403(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fe02d8cba20b403"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fe02d8cba20b403(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FE02D8CBA20B403,
        GROUP_NAME,
        "count_rust_b_d_9_12_2fe02d8cba20b403"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fe02d8cba20b403)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fe02d8cba20b403)]
    fn reference_2fe02d8cba20b403(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fe02d8cba20b403"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28617e02d341d2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28617E02D341D2A8,
        GROUP_NAME,
        "count_python_bticket_d_b_28617e02d341d2a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28617e02d341d2a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28617e02d341d2a8)]
    fn native_28617e02d341d2a8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28617e02d341d2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28617e02d341d2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28617E02D341D2A8,
        GROUP_NAME,
        "count_rust_bticket_d_b_28617e02d341d2a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28617e02d341d2a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28617e02d341d2a8)]
    fn rust_28617e02d341d2a8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28617e02d341d2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28617e02d341d2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28617E02D341D2A8,
        GROUP_NAME,
        "count_rust_bticket_d_b_28617e02d341d2a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28617e02d341d2a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28617e02d341d2a8)]
    fn reference_28617e02d341d2a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28617e02d341d2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2468eb653006447b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2468EB653006447B,
        GROUP_NAME,
        "count_python_bp_a_z_2468eb653006447b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2468eb653006447b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2468eb653006447b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2468eb653006447b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2468eb653006447b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2468eb653006447b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2468eb653006447b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2468eb653006447b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2468eb653006447b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2468eb653006447b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2468eb653006447b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2468eb653006447b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2468eb653006447b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2468eb653006447b)]
    fn native_2468eb653006447b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2468eb653006447b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2468eb653006447b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2468EB653006447B,
        GROUP_NAME,
        "count_rust_bp_a_z_2468eb653006447b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2468eb653006447b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2468eb653006447b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2468eb653006447b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2468eb653006447b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2468eb653006447b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2468eb653006447b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2468eb653006447b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2468eb653006447b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2468eb653006447b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2468eb653006447b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2468eb653006447b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2468eb653006447b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2468eb653006447b)]
    fn rust_2468eb653006447b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2468eb653006447b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2468eb653006447b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2468EB653006447B,
        GROUP_NAME,
        "count_rust_bp_a_z_2468eb653006447b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2468eb653006447b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2468eb653006447b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2468eb653006447b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2468eb653006447b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2468eb653006447b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2468eb653006447b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2468eb653006447b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2468eb653006447b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2468eb653006447b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2468eb653006447b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2468eb653006447b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2468eb653006447b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2468eb653006447b)]
    fn reference_2468eb653006447b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2468eb653006447b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2248c76a00529882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2248C76A00529882,
        GROUP_NAME,
        "count_python_bm_2248c76a00529882"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2248c76a00529882)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2248c76a00529882)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2248c76a00529882)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2248c76a00529882)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2248c76a00529882)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2248c76a00529882)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2248c76a00529882)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2248c76a00529882)]
    #[bench::space_run(args = (8usize), setup = setup_native_2248c76a00529882)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2248c76a00529882)]
    #[bench::alternating(args = (10usize), setup = setup_native_2248c76a00529882)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2248c76a00529882)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2248c76a00529882)]
    fn native_2248c76a00529882(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2248c76a00529882"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2248c76a00529882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2248C76A00529882, GROUP_NAME, "count_rust_bm_2248c76a00529882")]
    #[bench::empty(args = (0usize), setup = setup_rust_2248c76a00529882)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2248c76a00529882)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2248c76a00529882)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2248c76a00529882)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2248c76a00529882)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2248c76a00529882)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2248c76a00529882)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2248c76a00529882)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2248c76a00529882)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2248c76a00529882)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2248c76a00529882)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2248c76a00529882)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2248c76a00529882)]
    fn rust_2248c76a00529882(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2248c76a00529882"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2248c76a00529882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2248C76A00529882,
        GROUP_NAME,
        "count_rust_bm_2248c76a00529882"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2248c76a00529882)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2248c76a00529882)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2248c76a00529882)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2248c76a00529882)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2248c76a00529882)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2248c76a00529882)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2248c76a00529882)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2248c76a00529882)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2248c76a00529882)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2248c76a00529882)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2248c76a00529882)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2248c76a00529882)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2248c76a00529882)]
    fn reference_2248c76a00529882(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2248c76a00529882"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54cc4b67d634c409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54CC4B67D634C409,
        GROUP_NAME,
        "count_python_bb_54cc4b67d634c409"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::space_run(args = (8usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::alternating(args = (10usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54cc4b67d634c409)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54cc4b67d634c409)]
    fn native_54cc4b67d634c409(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54cc4b67d634c409"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54cc4b67d634c409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_54CC4B67D634C409, GROUP_NAME, "count_rust_bb_54cc4b67d634c409")]
    #[bench::empty(args = (0usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54cc4b67d634c409)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54cc4b67d634c409)]
    fn rust_54cc4b67d634c409(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54cc4b67d634c409"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54cc4b67d634c409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54CC4B67D634C409,
        GROUP_NAME,
        "count_rust_bb_54cc4b67d634c409"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54cc4b67d634c409)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54cc4b67d634c409)]
    fn reference_54cc4b67d634c409(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54cc4b67d634c409"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b61ccc36a48502ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B61CCC36A48502EA,
        GROUP_NAME,
        "count_python_bu_b61ccc36a48502ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b61ccc36a48502ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b61ccc36a48502ea)]
    fn native_b61ccc36a48502ea(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b61ccc36a48502ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b61ccc36a48502ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B61CCC36A48502EA, GROUP_NAME, "count_rust_bu_b61ccc36a48502ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b61ccc36a48502ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b61ccc36a48502ea)]
    fn rust_b61ccc36a48502ea(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b61ccc36a48502ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b61ccc36a48502ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B61CCC36A48502EA,
        GROUP_NAME,
        "count_rust_bu_b61ccc36a48502ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b61ccc36a48502ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b61ccc36a48502ea)]
    fn reference_b61ccc36a48502ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b61ccc36a48502ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3b024b7c3bab800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3B024B7C3BAB800,
        GROUP_NAME,
        "count_python_bc_e3b024b7c3bab800"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3b024b7c3bab800)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3b024b7c3bab800)]
    fn native_e3b024b7c3bab800(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3b024b7c3bab800"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3b024b7c3bab800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E3B024B7C3BAB800, GROUP_NAME, "count_rust_bc_e3b024b7c3bab800")]
    #[bench::empty(args = (0usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3b024b7c3bab800)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3b024b7c3bab800)]
    fn rust_e3b024b7c3bab800(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3b024b7c3bab800"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3b024b7c3bab800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3B024B7C3BAB800,
        GROUP_NAME,
        "count_rust_bc_e3b024b7c3bab800"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3b024b7c3bab800)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3b024b7c3bab800)]
    fn reference_e3b024b7c3bab800(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3b024b7c3bab800"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efdbf7ad75980c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFDBF7AD75980C8E,
        GROUP_NAME,
        "count_python_bi_efdbf7ad75980c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efdbf7ad75980c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efdbf7ad75980c8e)]
    fn native_efdbf7ad75980c8e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efdbf7ad75980c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efdbf7ad75980c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EFDBF7AD75980C8E, GROUP_NAME, "count_rust_bi_efdbf7ad75980c8e")]
    #[bench::empty(args = (0usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efdbf7ad75980c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efdbf7ad75980c8e)]
    fn rust_efdbf7ad75980c8e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efdbf7ad75980c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efdbf7ad75980c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFDBF7AD75980C8E,
        GROUP_NAME,
        "count_rust_bi_efdbf7ad75980c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efdbf7ad75980c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efdbf7ad75980c8e)]
    fn reference_efdbf7ad75980c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efdbf7ad75980c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50cf3721d968d93a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50CF3721D968D93A,
        GROUP_NAME,
        "count_python_bl_50cf3721d968d93a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::space_run(args = (8usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::alternating(args = (10usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50cf3721d968d93a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50cf3721d968d93a)]
    fn native_50cf3721d968d93a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50cf3721d968d93a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50cf3721d968d93a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_50CF3721D968D93A, GROUP_NAME, "count_rust_bl_50cf3721d968d93a")]
    #[bench::empty(args = (0usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50cf3721d968d93a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50cf3721d968d93a)]
    fn rust_50cf3721d968d93a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50cf3721d968d93a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50cf3721d968d93a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50CF3721D968D93A,
        GROUP_NAME,
        "count_rust_bl_50cf3721d968d93a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50cf3721d968d93a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50cf3721d968d93a)]
    fn reference_50cf3721d968d93a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50cf3721d968d93a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5f9eb19b1ec3bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5F9EB19B1EC3BB0,
        GROUP_NAME,
        "count_python_br_c5f9eb19b1ec3bb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5f9eb19b1ec3bb0)]
    fn native_c5f9eb19b1ec3bb0(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5f9eb19b1ec3bb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5f9eb19b1ec3bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C5F9EB19B1EC3BB0, GROUP_NAME, "count_rust_br_c5f9eb19b1ec3bb0")]
    #[bench::empty(args = (0usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5f9eb19b1ec3bb0)]
    fn rust_c5f9eb19b1ec3bb0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5f9eb19b1ec3bb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5f9eb19b1ec3bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5F9EB19B1EC3BB0,
        GROUP_NAME,
        "count_rust_br_c5f9eb19b1ec3bb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5f9eb19b1ec3bb0)]
    fn reference_c5f9eb19b1ec3bb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5f9eb19b1ec3bb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d2da93287df8400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D2DA93287DF8400,
        GROUP_NAME,
        "count_python_b0_3_9_d_1d2da93287df8400"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d2da93287df8400)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d2da93287df8400)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d2da93287df8400)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d2da93287df8400)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d2da93287df8400)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d2da93287df8400)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d2da93287df8400)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d2da93287df8400)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d2da93287df8400)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d2da93287df8400)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d2da93287df8400)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d2da93287df8400)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d2da93287df8400)]
    fn native_1d2da93287df8400(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d2da93287df8400"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d2da93287df8400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D2DA93287DF8400,
        GROUP_NAME,
        "count_rust_b0_3_9_d_1d2da93287df8400"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d2da93287df8400)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d2da93287df8400)]
    fn rust_1d2da93287df8400(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d2da93287df8400"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d2da93287df8400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D2DA93287DF8400,
        GROUP_NAME,
        "count_rust_b0_3_9_d_1d2da93287df8400"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d2da93287df8400)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d2da93287df8400)]
    fn reference_1d2da93287df8400(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d2da93287df8400"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5dde093fd3902495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DDE093FD3902495,
        GROUP_NAME,
        "count_python_bticket_d_b_5dde093fd3902495"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5dde093fd3902495)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5dde093fd3902495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5dde093fd3902495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5dde093fd3902495)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5dde093fd3902495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5dde093fd3902495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5dde093fd3902495)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5dde093fd3902495)]
    #[bench::space_run(args = (8usize), setup = setup_native_5dde093fd3902495)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5dde093fd3902495)]
    #[bench::alternating(args = (10usize), setup = setup_native_5dde093fd3902495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5dde093fd3902495)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5dde093fd3902495)]
    fn native_5dde093fd3902495(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5dde093fd3902495"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5dde093fd3902495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DDE093FD3902495,
        GROUP_NAME,
        "count_rust_bticket_d_b_5dde093fd3902495"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5dde093fd3902495)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5dde093fd3902495)]
    fn rust_5dde093fd3902495(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5dde093fd3902495"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dde093fd3902495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DDE093FD3902495,
        GROUP_NAME,
        "count_rust_bticket_d_b_5dde093fd3902495"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dde093fd3902495)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dde093fd3902495)]
    fn reference_5dde093fd3902495(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dde093fd3902495"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35744bcdc72c38a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35744BCDC72C38A9,
        GROUP_NAME,
        "count_python_bg_d_1_3_35744bcdc72c38a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35744bcdc72c38a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35744bcdc72c38a9)]
    fn native_35744bcdc72c38a9(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35744bcdc72c38a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35744bcdc72c38a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35744BCDC72C38A9,
        GROUP_NAME,
        "count_rust_bg_d_1_3_35744bcdc72c38a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35744bcdc72c38a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35744bcdc72c38a9)]
    fn rust_35744bcdc72c38a9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35744bcdc72c38a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35744bcdc72c38a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35744BCDC72C38A9,
        GROUP_NAME,
        "count_rust_bg_d_1_3_35744bcdc72c38a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35744bcdc72c38a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35744bcdc72c38a9)]
    fn reference_35744bcdc72c38a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35744bcdc72c38a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09f8b94266a99a5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09F8B94266A99A5E,
        GROUP_NAME,
        "count_python_bgate_s_a_za_09f8b94266a99a5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09f8b94266a99a5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09f8b94266a99a5e)]
    fn native_09f8b94266a99a5e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09f8b94266a99a5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09f8b94266a99a5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09F8B94266A99A5E,
        GROUP_NAME,
        "count_rust_bgate_s_a_za_09f8b94266a99a5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09f8b94266a99a5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09f8b94266a99a5e)]
    fn rust_09f8b94266a99a5e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09f8b94266a99a5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09f8b94266a99a5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09F8B94266A99A5E,
        GROUP_NAME,
        "count_rust_bgate_s_a_za_09f8b94266a99a5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09f8b94266a99a5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09f8b94266a99a5e)]
    fn reference_09f8b94266a99a5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09f8b94266a99a5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee517eb7abb8e750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE517EB7ABB8E750,
        GROUP_NAME,
        "count_python_bcustomer_id_s_s_ee517eb7abb8e750"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee517eb7abb8e750)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee517eb7abb8e750)]
    fn native_ee517eb7abb8e750(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee517eb7abb8e750"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee517eb7abb8e750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE517EB7ABB8E750,
        GROUP_NAME,
        "count_rust_bcustomer_id_s_s_ee517eb7abb8e750"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee517eb7abb8e750)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee517eb7abb8e750)]
    fn rust_ee517eb7abb8e750(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee517eb7abb8e750"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee517eb7abb8e750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE517EB7ABB8E750,
        GROUP_NAME,
        "count_rust_bcustomer_id_s_s_ee517eb7abb8e750"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee517eb7abb8e750)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee517eb7abb8e750)]
    fn reference_ee517eb7abb8e750(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee517eb7abb8e750"
        );
        std::hint::black_box(result)
    }
    fn setup_native_626e811770b0f0f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_626E811770B0F0F0,
        GROUP_NAME,
        "count_python_bkind_s_s_p_626e811770b0f0f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_626e811770b0f0f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_626e811770b0f0f0)]
    fn native_626e811770b0f0f0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_626e811770b0f0f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_626e811770b0f0f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_626E811770B0F0F0,
        GROUP_NAME,
        "count_rust_bkind_s_s_p_626e811770b0f0f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_626e811770b0f0f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_626e811770b0f0f0)]
    fn rust_626e811770b0f0f0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_626e811770b0f0f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_626e811770b0f0f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_626E811770B0F0F0,
        GROUP_NAME,
        "count_rust_bkind_s_s_p_626e811770b0f0f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_626e811770b0f0f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_626e811770b0f0f0)]
    fn reference_626e811770b0f0f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_626e811770b0f0f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0b3d7d90bf8dd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0B3D7D90BF8DD2E,
        GROUP_NAME,
        "count_python_bselected_int_kind_s_d0b3d7d90bf8dd2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0b3d7d90bf8dd2e)]
    fn native_d0b3d7d90bf8dd2e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0b3d7d90bf8dd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0b3d7d90bf8dd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0B3D7D90BF8DD2E,
        GROUP_NAME,
        "count_rust_bselected_int_kind_s_d0b3d7d90bf8dd2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0b3d7d90bf8dd2e)]
    fn rust_d0b3d7d90bf8dd2e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0b3d7d90bf8dd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0b3d7d90bf8dd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0B3D7D90BF8DD2E,
        GROUP_NAME,
        "count_rust_bselected_int_kind_s_d0b3d7d90bf8dd2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0b3d7d90bf8dd2e)]
    fn reference_d0b3d7d90bf8dd2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0b3d7d90bf8dd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1654aab124cbfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1654AAB124CBFDF,
        GROUP_NAME,
        "count_python_b_sql_constraints_s_d1654aab124cbfdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1654aab124cbfdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1654aab124cbfdf)]
    fn native_d1654aab124cbfdf(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1654aab124cbfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1654aab124cbfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1654AAB124CBFDF,
        GROUP_NAME,
        "count_rust_b_sql_constraints_s_d1654aab124cbfdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1654aab124cbfdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1654aab124cbfdf)]
    fn rust_d1654aab124cbfdf(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1654aab124cbfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1654aab124cbfdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1654AAB124CBFDF,
        GROUP_NAME,
        "count_rust_b_sql_constraints_s_d1654aab124cbfdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1654aab124cbfdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1654aab124cbfdf)]
    fn reference_d1654aab124cbfdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1654aab124cbfdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc323e4624638206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC323E4624638206,
        GROUP_NAME,
        "count_python_b10_d_1_4_cc323e4624638206"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc323e4624638206)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc323e4624638206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc323e4624638206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc323e4624638206)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc323e4624638206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc323e4624638206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc323e4624638206)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc323e4624638206)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc323e4624638206)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc323e4624638206)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc323e4624638206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc323e4624638206)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc323e4624638206)]
    fn native_cc323e4624638206(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc323e4624638206"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc323e4624638206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC323E4624638206,
        GROUP_NAME,
        "count_rust_b10_d_1_4_cc323e4624638206"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc323e4624638206)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc323e4624638206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc323e4624638206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc323e4624638206)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc323e4624638206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc323e4624638206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc323e4624638206)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc323e4624638206)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc323e4624638206)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc323e4624638206)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc323e4624638206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc323e4624638206)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc323e4624638206)]
    fn rust_cc323e4624638206(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc323e4624638206"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc323e4624638206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC323E4624638206,
        GROUP_NAME,
        "count_rust_b10_d_1_4_cc323e4624638206"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc323e4624638206)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc323e4624638206)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc323e4624638206)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc323e4624638206)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc323e4624638206)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc323e4624638206)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc323e4624638206)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc323e4624638206)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc323e4624638206)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc323e4624638206)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc323e4624638206)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc323e4624638206)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc323e4624638206)]
    fn reference_cc323e4624638206(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc323e4624638206"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d84c501e2d06ac4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D84C501E2D06AC4,
        GROUP_NAME,
        "count_python_bpy_thon_23_d_4d84c501e2d06ac4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d84c501e2d06ac4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d84c501e2d06ac4)]
    fn native_4d84c501e2d06ac4(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d84c501e2d06ac4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d84c501e2d06ac4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D84C501E2D06AC4,
        GROUP_NAME,
        "count_rust_bpy_thon_23_d_4d84c501e2d06ac4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d84c501e2d06ac4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d84c501e2d06ac4)]
    fn rust_4d84c501e2d06ac4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d84c501e2d06ac4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d84c501e2d06ac4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D84C501E2D06AC4,
        GROUP_NAME,
        "count_rust_bpy_thon_23_d_4d84c501e2d06ac4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d84c501e2d06ac4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d84c501e2d06ac4)]
    fn reference_4d84c501e2d06ac4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d84c501e2d06ac4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93c376000a2506b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93C376000A2506B9,
        GROUP_NAME,
        "count_python_s_d_d_d_93c376000a2506b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93c376000a2506b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93c376000a2506b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93c376000a2506b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93c376000a2506b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93c376000a2506b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93c376000a2506b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93c376000a2506b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93c376000a2506b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_93c376000a2506b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93c376000a2506b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_93c376000a2506b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93c376000a2506b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93c376000a2506b9)]
    fn native_93c376000a2506b9(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93c376000a2506b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93c376000a2506b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93C376000A2506B9,
        GROUP_NAME,
        "count_rust_s_d_d_d_93c376000a2506b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93c376000a2506b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93c376000a2506b9)]
    fn rust_93c376000a2506b9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93c376000a2506b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93c376000a2506b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93C376000A2506B9,
        GROUP_NAME,
        "count_rust_s_d_d_d_93c376000a2506b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93c376000a2506b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93c376000a2506b9)]
    fn reference_93c376000a2506b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93c376000a2506b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e5e72e3e31f05ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E5E72E3E31F05AD,
        GROUP_NAME,
        "count_python_s_d_6e5e72e3e31f05ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e5e72e3e31f05ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e5e72e3e31f05ad)]
    fn native_6e5e72e3e31f05ad(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e5e72e3e31f05ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e5e72e3e31f05ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E5E72E3E31F05AD, GROUP_NAME, "count_rust_s_d_6e5e72e3e31f05ad")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e5e72e3e31f05ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e5e72e3e31f05ad)]
    fn rust_6e5e72e3e31f05ad(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e5e72e3e31f05ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e5e72e3e31f05ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E5E72E3E31F05AD,
        GROUP_NAME,
        "count_rust_s_d_6e5e72e3e31f05ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e5e72e3e31f05ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e5e72e3e31f05ad)]
    fn reference_6e5e72e3e31f05ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e5e72e3e31f05ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a967d23aed9fbb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A967D23AED9FBB43,
        GROUP_NAME,
        "count_python_s_d_a967d23aed9fbb43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::space_run(args = (8usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::alternating(args = (10usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a967d23aed9fbb43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a967d23aed9fbb43)]
    fn native_a967d23aed9fbb43(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a967d23aed9fbb43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a967d23aed9fbb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A967D23AED9FBB43, GROUP_NAME, "count_rust_s_d_a967d23aed9fbb43")]
    #[bench::empty(args = (0usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a967d23aed9fbb43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a967d23aed9fbb43)]
    fn rust_a967d23aed9fbb43(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a967d23aed9fbb43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a967d23aed9fbb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A967D23AED9FBB43,
        GROUP_NAME,
        "count_rust_s_d_a967d23aed9fbb43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a967d23aed9fbb43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a967d23aed9fbb43)]
    fn reference_a967d23aed9fbb43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a967d23aed9fbb43"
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
                criterion::BenchmarkId::new(NATIVE_86C2FA53613A4981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86c2fa53613a4981(regime);
                    bencher.iter(|| native_86c2fa53613a4981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86C2FA53613A4981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86c2fa53613a4981(regime);
                    bencher.iter(|| rust_86c2fa53613a4981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86C2FA53613A4981.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86c2fa53613a4981(regime);
                    bencher.iter(|| reference_86c2fa53613a4981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4648603DF30AFE2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4648603df30afe2f(regime);
                    bencher.iter(|| native_4648603df30afe2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4648603DF30AFE2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4648603df30afe2f(regime);
                    bencher.iter(|| rust_4648603df30afe2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4648603DF30AFE2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4648603df30afe2f(regime);
                    bencher.iter(|| reference_4648603df30afe2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6732CE537097A71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6732ce537097a71(regime);
                    bencher.iter(|| native_c6732ce537097a71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6732CE537097A71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6732ce537097a71(regime);
                    bencher.iter(|| rust_c6732ce537097a71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6732CE537097A71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6732ce537097a71(regime);
                    bencher.iter(|| reference_c6732ce537097a71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D561FA7D184B6CE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d561fa7d184b6ce6(regime);
                    bencher.iter(|| native_d561fa7d184b6ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D561FA7D184B6CE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d561fa7d184b6ce6(regime);
                    bencher.iter(|| rust_d561fa7d184b6ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D561FA7D184B6CE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d561fa7d184b6ce6(regime);
                    bencher.iter(|| reference_d561fa7d184b6ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0153A15EE9ABFE52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0153a15ee9abfe52(regime);
                    bencher.iter(|| native_0153a15ee9abfe52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0153A15EE9ABFE52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0153a15ee9abfe52(regime);
                    bencher.iter(|| rust_0153a15ee9abfe52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0153A15EE9ABFE52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0153a15ee9abfe52(regime);
                    bencher.iter(|| reference_0153a15ee9abfe52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A33CEFE02355F850.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a33cefe02355f850(regime);
                    bencher.iter(|| native_a33cefe02355f850(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A33CEFE02355F850.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a33cefe02355f850(regime);
                    bencher.iter(|| rust_a33cefe02355f850(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A33CEFE02355F850.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a33cefe02355f850(regime);
                    bencher.iter(|| reference_a33cefe02355f850(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE46DF45EC60EAFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce46df45ec60eafe(regime);
                    bencher.iter(|| native_ce46df45ec60eafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE46DF45EC60EAFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce46df45ec60eafe(regime);
                    bencher.iter(|| rust_ce46df45ec60eafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE46DF45EC60EAFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce46df45ec60eafe(regime);
                    bencher.iter(|| reference_ce46df45ec60eafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3BBF34BAEEDE4CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3bbf34baeede4cf(regime);
                    bencher.iter(|| native_a3bbf34baeede4cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3BBF34BAEEDE4CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3bbf34baeede4cf(regime);
                    bencher.iter(|| rust_a3bbf34baeede4cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3BBF34BAEEDE4CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3bbf34baeede4cf(regime);
                    bencher.iter(|| reference_a3bbf34baeede4cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F55A7B51A69D1F9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f55a7b51a69d1f9a(regime);
                    bencher.iter(|| native_f55a7b51a69d1f9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F55A7B51A69D1F9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f55a7b51a69d1f9a(regime);
                    bencher.iter(|| rust_f55a7b51a69d1f9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F55A7B51A69D1F9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f55a7b51a69d1f9a(regime);
                    bencher.iter(|| reference_f55a7b51a69d1f9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2FE02D8CBA20B403.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fe02d8cba20b403(regime);
                    bencher.iter(|| native_2fe02d8cba20b403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FE02D8CBA20B403.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fe02d8cba20b403(regime);
                    bencher.iter(|| rust_2fe02d8cba20b403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FE02D8CBA20B403.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fe02d8cba20b403(regime);
                    bencher.iter(|| reference_2fe02d8cba20b403(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28617E02D341D2A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28617e02d341d2a8(regime);
                    bencher.iter(|| native_28617e02d341d2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28617E02D341D2A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28617e02d341d2a8(regime);
                    bencher.iter(|| rust_28617e02d341d2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28617E02D341D2A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28617e02d341d2a8(regime);
                    bencher.iter(|| reference_28617e02d341d2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2468EB653006447B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2468eb653006447b(regime);
                    bencher.iter(|| native_2468eb653006447b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2468EB653006447B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2468eb653006447b(regime);
                    bencher.iter(|| rust_2468eb653006447b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2468EB653006447B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2468eb653006447b(regime);
                    bencher.iter(|| reference_2468eb653006447b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2248C76A00529882.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2248c76a00529882(regime);
                    bencher.iter(|| native_2248c76a00529882(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2248C76A00529882.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2248c76a00529882(regime);
                    bencher.iter(|| rust_2248c76a00529882(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2248C76A00529882.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2248c76a00529882(regime);
                    bencher.iter(|| reference_2248c76a00529882(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54CC4B67D634C409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54cc4b67d634c409(regime);
                    bencher.iter(|| native_54cc4b67d634c409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54CC4B67D634C409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54cc4b67d634c409(regime);
                    bencher.iter(|| rust_54cc4b67d634c409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54CC4B67D634C409.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54cc4b67d634c409(regime);
                    bencher.iter(|| reference_54cc4b67d634c409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B61CCC36A48502EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b61ccc36a48502ea(regime);
                    bencher.iter(|| native_b61ccc36a48502ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B61CCC36A48502EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b61ccc36a48502ea(regime);
                    bencher.iter(|| rust_b61ccc36a48502ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B61CCC36A48502EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b61ccc36a48502ea(regime);
                    bencher.iter(|| reference_b61ccc36a48502ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3B024B7C3BAB800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3b024b7c3bab800(regime);
                    bencher.iter(|| native_e3b024b7c3bab800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3B024B7C3BAB800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3b024b7c3bab800(regime);
                    bencher.iter(|| rust_e3b024b7c3bab800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3B024B7C3BAB800.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3b024b7c3bab800(regime);
                    bencher.iter(|| reference_e3b024b7c3bab800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFDBF7AD75980C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efdbf7ad75980c8e(regime);
                    bencher.iter(|| native_efdbf7ad75980c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFDBF7AD75980C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efdbf7ad75980c8e(regime);
                    bencher.iter(|| rust_efdbf7ad75980c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFDBF7AD75980C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efdbf7ad75980c8e(regime);
                    bencher.iter(|| reference_efdbf7ad75980c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50CF3721D968D93A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50cf3721d968d93a(regime);
                    bencher.iter(|| native_50cf3721d968d93a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50CF3721D968D93A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50cf3721d968d93a(regime);
                    bencher.iter(|| rust_50cf3721d968d93a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50CF3721D968D93A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50cf3721d968d93a(regime);
                    bencher.iter(|| reference_50cf3721d968d93a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5F9EB19B1EC3BB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5f9eb19b1ec3bb0(regime);
                    bencher.iter(|| native_c5f9eb19b1ec3bb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5F9EB19B1EC3BB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5f9eb19b1ec3bb0(regime);
                    bencher.iter(|| rust_c5f9eb19b1ec3bb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5F9EB19B1EC3BB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5f9eb19b1ec3bb0(regime);
                    bencher.iter(|| reference_c5f9eb19b1ec3bb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D2DA93287DF8400.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d2da93287df8400(regime);
                    bencher.iter(|| native_1d2da93287df8400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D2DA93287DF8400.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d2da93287df8400(regime);
                    bencher.iter(|| rust_1d2da93287df8400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D2DA93287DF8400.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d2da93287df8400(regime);
                    bencher.iter(|| reference_1d2da93287df8400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DDE093FD3902495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5dde093fd3902495(regime);
                    bencher.iter(|| native_5dde093fd3902495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DDE093FD3902495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5dde093fd3902495(regime);
                    bencher.iter(|| rust_5dde093fd3902495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DDE093FD3902495.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dde093fd3902495(regime);
                    bencher.iter(|| reference_5dde093fd3902495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35744BCDC72C38A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35744bcdc72c38a9(regime);
                    bencher.iter(|| native_35744bcdc72c38a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35744BCDC72C38A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35744bcdc72c38a9(regime);
                    bencher.iter(|| rust_35744bcdc72c38a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35744BCDC72C38A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35744bcdc72c38a9(regime);
                    bencher.iter(|| reference_35744bcdc72c38a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09F8B94266A99A5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09f8b94266a99a5e(regime);
                    bencher.iter(|| native_09f8b94266a99a5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09F8B94266A99A5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09f8b94266a99a5e(regime);
                    bencher.iter(|| rust_09f8b94266a99a5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09F8B94266A99A5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09f8b94266a99a5e(regime);
                    bencher.iter(|| reference_09f8b94266a99a5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE517EB7ABB8E750.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee517eb7abb8e750(regime);
                    bencher.iter(|| native_ee517eb7abb8e750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE517EB7ABB8E750.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee517eb7abb8e750(regime);
                    bencher.iter(|| rust_ee517eb7abb8e750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE517EB7ABB8E750.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee517eb7abb8e750(regime);
                    bencher.iter(|| reference_ee517eb7abb8e750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_626E811770B0F0F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_626e811770b0f0f0(regime);
                    bencher.iter(|| native_626e811770b0f0f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_626E811770B0F0F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_626e811770b0f0f0(regime);
                    bencher.iter(|| rust_626e811770b0f0f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_626E811770B0F0F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_626e811770b0f0f0(regime);
                    bencher.iter(|| reference_626e811770b0f0f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0B3D7D90BF8DD2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0b3d7d90bf8dd2e(regime);
                    bencher.iter(|| native_d0b3d7d90bf8dd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0B3D7D90BF8DD2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0b3d7d90bf8dd2e(regime);
                    bencher.iter(|| rust_d0b3d7d90bf8dd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0B3D7D90BF8DD2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0b3d7d90bf8dd2e(regime);
                    bencher.iter(|| reference_d0b3d7d90bf8dd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1654AAB124CBFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1654aab124cbfdf(regime);
                    bencher.iter(|| native_d1654aab124cbfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1654AAB124CBFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1654aab124cbfdf(regime);
                    bencher.iter(|| rust_d1654aab124cbfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1654AAB124CBFDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1654aab124cbfdf(regime);
                    bencher.iter(|| reference_d1654aab124cbfdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC323E4624638206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc323e4624638206(regime);
                    bencher.iter(|| native_cc323e4624638206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC323E4624638206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc323e4624638206(regime);
                    bencher.iter(|| rust_cc323e4624638206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC323E4624638206.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc323e4624638206(regime);
                    bencher.iter(|| reference_cc323e4624638206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D84C501E2D06AC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d84c501e2d06ac4(regime);
                    bencher.iter(|| native_4d84c501e2d06ac4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D84C501E2D06AC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d84c501e2d06ac4(regime);
                    bencher.iter(|| rust_4d84c501e2d06ac4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D84C501E2D06AC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d84c501e2d06ac4(regime);
                    bencher.iter(|| reference_4d84c501e2d06ac4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93C376000A2506B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93c376000a2506b9(regime);
                    bencher.iter(|| native_93c376000a2506b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93C376000A2506B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93c376000a2506b9(regime);
                    bencher.iter(|| rust_93c376000a2506b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93C376000A2506B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93c376000a2506b9(regime);
                    bencher.iter(|| reference_93c376000a2506b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E5E72E3E31F05AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e5e72e3e31f05ad(regime);
                    bencher.iter(|| native_6e5e72e3e31f05ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E5E72E3E31F05AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e5e72e3e31f05ad(regime);
                    bencher.iter(|| rust_6e5e72e3e31f05ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E5E72E3E31F05AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e5e72e3e31f05ad(regime);
                    bencher.iter(|| reference_6e5e72e3e31f05ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A967D23AED9FBB43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a967d23aed9fbb43(regime);
                    bencher.iter(|| native_a967d23aed9fbb43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A967D23AED9FBB43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a967d23aed9fbb43(regime);
                    bencher.iter(|| rust_a967d23aed9fbb43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A967D23AED9FBB43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a967d23aed9fbb43(regime);
                    bencher.iter(|| reference_a967d23aed9fbb43(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_86C2FA53613A4981 , RUST_86C2FA53613A4981 , REFERENCE_86C2FA53613A4981 , NATIVE_4648603DF30AFE2F , RUST_4648603DF30AFE2F , REFERENCE_4648603DF30AFE2F , NATIVE_C6732CE537097A71 , RUST_C6732CE537097A71 , REFERENCE_C6732CE537097A71 , NATIVE_D561FA7D184B6CE6 , RUST_D561FA7D184B6CE6 , REFERENCE_D561FA7D184B6CE6 , NATIVE_0153A15EE9ABFE52 , RUST_0153A15EE9ABFE52 , REFERENCE_0153A15EE9ABFE52 , NATIVE_A33CEFE02355F850 , RUST_A33CEFE02355F850 , REFERENCE_A33CEFE02355F850 , NATIVE_CE46DF45EC60EAFE , RUST_CE46DF45EC60EAFE , REFERENCE_CE46DF45EC60EAFE , NATIVE_A3BBF34BAEEDE4CF , RUST_A3BBF34BAEEDE4CF , REFERENCE_A3BBF34BAEEDE4CF , NATIVE_F55A7B51A69D1F9A , RUST_F55A7B51A69D1F9A , REFERENCE_F55A7B51A69D1F9A , NATIVE_2FE02D8CBA20B403 , RUST_2FE02D8CBA20B403 , REFERENCE_2FE02D8CBA20B403 , NATIVE_28617E02D341D2A8 , RUST_28617E02D341D2A8 , REFERENCE_28617E02D341D2A8 , NATIVE_2468EB653006447B , RUST_2468EB653006447B , REFERENCE_2468EB653006447B , NATIVE_2248C76A00529882 , RUST_2248C76A00529882 , REFERENCE_2248C76A00529882 , NATIVE_54CC4B67D634C409 , RUST_54CC4B67D634C409 , REFERENCE_54CC4B67D634C409 , NATIVE_B61CCC36A48502EA , RUST_B61CCC36A48502EA , REFERENCE_B61CCC36A48502EA , NATIVE_E3B024B7C3BAB800 , RUST_E3B024B7C3BAB800 , REFERENCE_E3B024B7C3BAB800 , NATIVE_EFDBF7AD75980C8E , RUST_EFDBF7AD75980C8E , REFERENCE_EFDBF7AD75980C8E , NATIVE_50CF3721D968D93A , RUST_50CF3721D968D93A , REFERENCE_50CF3721D968D93A , NATIVE_C5F9EB19B1EC3BB0 , RUST_C5F9EB19B1EC3BB0 , REFERENCE_C5F9EB19B1EC3BB0 , NATIVE_1D2DA93287DF8400 , RUST_1D2DA93287DF8400 , REFERENCE_1D2DA93287DF8400 , NATIVE_5DDE093FD3902495 , RUST_5DDE093FD3902495 , REFERENCE_5DDE093FD3902495 , NATIVE_35744BCDC72C38A9 , RUST_35744BCDC72C38A9 , REFERENCE_35744BCDC72C38A9 , NATIVE_09F8B94266A99A5E , RUST_09F8B94266A99A5E , REFERENCE_09F8B94266A99A5E , NATIVE_EE517EB7ABB8E750 , RUST_EE517EB7ABB8E750 , REFERENCE_EE517EB7ABB8E750 , NATIVE_626E811770B0F0F0 , RUST_626E811770B0F0F0 , REFERENCE_626E811770B0F0F0 , NATIVE_D0B3D7D90BF8DD2E , RUST_D0B3D7D90BF8DD2E , REFERENCE_D0B3D7D90BF8DD2E , NATIVE_D1654AAB124CBFDF , RUST_D1654AAB124CBFDF , REFERENCE_D1654AAB124CBFDF , NATIVE_CC323E4624638206 , RUST_CC323E4624638206 , REFERENCE_CC323E4624638206 , NATIVE_4D84C501E2D06AC4 , RUST_4D84C501E2D06AC4 , REFERENCE_4D84C501E2D06AC4 , NATIVE_93C376000A2506B9 , RUST_93C376000A2506B9 , REFERENCE_93C376000A2506B9 , NATIVE_6E5E72E3E31F05AD , RUST_6E5E72E3E31F05AD , REFERENCE_6E5E72E3E31F05AD , NATIVE_A967D23AED9FBB43 , RUST_A967D23AED9FBB43 , REFERENCE_A967D23AED9FBB43] , } , } ,);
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
