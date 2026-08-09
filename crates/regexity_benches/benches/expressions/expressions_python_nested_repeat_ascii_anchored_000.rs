//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_ascii_anchored_000";
regexity::regex!(
    Native0,
    "^(?P<name>[A-Z0-9](?:[A-Z0-9._-]*[A-Z0-9])?)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(?P<name>[A-Z0-9](?:[A-Z0-9._-]*[A-Z0-9])?)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^[A-Za-z][A-Za-z0-9+\\-+.]*(::[A-Za-z0-9+\\-+.]+)*://",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^[A-Za-z][A-Za-z0-9+\\-+.]*(::[A-Za-z0-9+\\-+.]+)*://",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[A-Za-z0-9][A-Za-z0-9.-]*(?::[0-9]{1,5})?$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^[A-Za-z0-9][A-Za-z0-9.-]*(?::[0-9]{1,5})?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^[a-z0-9]([a-z0-9.-]*[a-z0-9])?$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-z0-9]([a-z0-9.-]*[a-z0-9])?$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-z]+(-[a-z]+)*$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-z]+(-[a-z]+)*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^[a-z0-9!#$%&'*+/=?^_`{|}~-]+(?:\\.[a-z0-9!#$%&'*+/=?^_`{|}~-]+)*@(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\\.)+[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^[a-z0-9!#$%&'*+/=?^_`{|}~-]+(?:\\.[a-z0-9!#$%&'*+/=?^_`{|}~-]+)*@(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\\.)+[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:[0-9]{1,3}\\.){3}[0-9]{1,3}$",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(?:[0-9]{1,3}\\.){3}[0-9]{1,3}$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^([a-zA-Z0-9]+(\\-[a-zA-Z0-9]+)*\\.)*[a-zA-Z0-9]+(\\-[a-zA-Z0-9]+)*\\.[a-zA-Z]{2,4}$",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^([a-zA-Z0-9]+(\\-[a-zA-Z0-9]+)*\\.)*[a-zA-Z0-9]+(\\-[a-zA-Z0-9]+)*\\.[a-zA-Z]{2,4}$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^([A-Za-z0-9_][A-Za-z0-9._-]*@)?[A-Za-z0-9_][A-Za-z0-9._-]*$",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^([A-Za-z0-9_][A-Za-z0-9._-]*@)?[A-Za-z0-9_][A-Za-z0-9._-]*$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^v?(?P<safe>(?:[0-9]+!)?[0-9]+(?:\\.[0-9]+)*)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^v?(?P<safe>(?:[0-9]+!)?[0-9]+(?:\\.[0-9]+)*)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^\\$\\{[A-Za-z0-9-_]+\\}(:\\$\\{[A-Za-z0-9-_]+\\})?$",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^\\$\\{[A-Za-z0-9-_]+\\}(:\\$\\{[A-Za-z0-9-_]+\\})?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^timsim(?:-[a-z0-9-]+)?$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^timsim(?:-[a-z0-9-]+)?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\n    # unsigned and/or (long) long, in any order, but at least one of them\n    (\n        ([uU]    ([lL]  |  (ll)  |  (LL))?)\n        |\n        (([lL]  |  (ll)  |  (LL))    [uU]?)\n    )\\b\n    # the ending word boundary is important for distinguishing\n    # between suffixes and UDLs in C++\n    ",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\n    # unsigned and/or (long) long, in any order, but at least one of them\n    (\n        ([uU]    ([lL]  |  (ll)  |  (LL))?)\n        |\n        (([lL]  |  (ll)  |  (LL))    [uU]?)\n    )\\b\n    # the ending word boundary is important for distinguishing\n    # between suffixes and UDLs in C++\n    ",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\n        ^\n        (?P<major>(?:0|[1-9][0-9]*))\n        \\.\n        (?P<minor>(?:0|[1-9][0-9]*))\n        \\.\n        (?P<patch>(?:0|[1-9][0-9]*))\n        (\\-(?P<prerelease>\n            (?:0|[1-9A-Za-z-][0-9A-Za-z-]*)\n            (\\.(?:0|[1-9A-Za-z-][0-9A-Za-z-]*))*\n        ))?\n        (\\+(?P<build>\n            [0-9A-Za-z-]+\n            (\\.[0-9A-Za-z-]+)*\n        ))?\n        $\n        ",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\n        ^\n        (?P<major>(?:0|[1-9][0-9]*))\n        \\.\n        (?P<minor>(?:0|[1-9][0-9]*))\n        \\.\n        (?P<patch>(?:0|[1-9][0-9]*))\n        (\\-(?P<prerelease>\n            (?:0|[1-9A-Za-z-][0-9A-Za-z-]*)\n            (\\.(?:0|[1-9A-Za-z-][0-9A-Za-z-]*))*\n        ))?\n        (\\+(?P<build>\n            [0-9A-Za-z-]+\n            (\\.[0-9A-Za-z-]+)*\n        ))?\n        $\n        ",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
static ENTRIES: [support::Entry; 14usize] = [
    support::Entry {
        local: 0usize,
        index: 9487usize,
        id: "196ebc692480282b",
        pattern: "^(?P<name>[A-Z0-9](?:[A-Z0-9._-]*[A-Z0-9])?)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/update_requirements.py#L486",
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
        index: 11205usize,
        id: "07001118c4825081",
        pattern: "^[A-Za-z][A-Za-z0-9+\\-+.]*(::[A-Za-z0-9+\\-+.]+)*://",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/common.py#L72",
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
        index: 15529usize,
        id: "490c5e3877dd2afd",
        pattern: "^[A-Za-z0-9][A-Za-z0-9.-]*(?::[0-9]{1,5})?$",
        engine: "Python re",
        url: "https://github.com/frankichen/github_mcp/blob/ba5482cf641a085374e88c4ef75a5317956d2df5/services/private-ci-agent/private_ci_agent/podman.py#L24",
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
        index: 15398usize,
        id: "bb441b1d02ef366c",
        pattern: "^[a-z0-9]([a-z0-9.-]*[a-z0-9])?$",
        engine: "Python re",
        url: "https://github.com/kike2638/Mempalace/blob/8ab251c452c43f2b07a76a28f2433e258307f571/tests/test_cursor_plugin_manifest.py#L66",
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
        index: 11616usize,
        id: "1487fcba017bca07",
        pattern: "^[a-z]+(-[a-z]+)*$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/exceptions/_base.py#L15",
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
        index: 14957usize,
        id: "aed8129103490a1a",
        pattern: "^[a-z0-9!#$%&'*+/=?^_`{|}~-]+(?:\\.[a-z0-9!#$%&'*+/=?^_`{|}~-]+)*@(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\\.)+[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$",
        engine: "Python re",
        url: "https://github.com/thinkst/canarytokens/blob/64edf02579bda2cb1e4ca5ece8dd9657ba16e5b3/canarytokens/queries.py#L718",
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
        index: 9137usize,
        id: "38d3bb60f1014480",
        pattern: "^(?:[0-9]{1,3}\\.){3}[0-9]{1,3}$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/compat.py#L324",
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
        index: 14923usize,
        id: "81ef8a4424d17cde",
        pattern: "^([a-zA-Z0-9]+(\\-[a-zA-Z0-9]+)*\\.)*[a-zA-Z0-9]+(\\-[a-zA-Z0-9]+)*\\.[a-zA-Z]{2,4}$",
        engine: "Python re",
        url: "https://github.com/firebreath/FireBreath/blob/d79534ef5a91d78debd7b102a640ff7857750e48/fbgen/gen_templates.py#L84",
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
        index: 15086usize,
        id: "d8ccdc557f825f8f",
        pattern: "^([A-Za-z0-9_][A-Za-z0-9._-]*@)?[A-Za-z0-9_][A-Za-z0-9._-]*$",
        engine: "Python re",
        url: "https://github.com/SQL-Storm/OLAPBench/blob/43ba9f130694eea12d9f4bd437d63643d3aded3b/visualize.py#L57",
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
        index: 12917usize,
        id: "49463d76e4c5217a",
        pattern: "^v?(?P<safe>(?:[0-9]+!)?[0-9]+(?:\\.[0-9]+)*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L143",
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
        index: 11704usize,
        id: "debf70cb12d46a3d",
        pattern: "^\\$\\{[A-Za-z0-9-_]+\\}(:\\$\\{[A-Za-z0-9-_]+\\})?$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/direct_url.py#L79",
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
        index: 15514usize,
        id: "19018b737f011946",
        pattern: "^timsim(?:-[a-z0-9-]+)?$",
        engine: "Python re",
        url: "https://github.com/theGreatHerrLebert/timsim-necro/blob/388c2cf1be15d144186f411e0c45473b03c60dab/flow/timsim_flow.py#L418",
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
        index: 36usize,
        id: "272eae35c24a0c55",
        pattern: "\n    # unsigned and/or (long) long, in any order, but at least one of them\n    (\n        ([uU]    ([lL]  |  (ll)  |  (LL))?)\n        |\n        (([lL]  |  (ll)  |  (LL))    [uU]?)\n    )\\b\n    # the ending word boundary is important for distinguishing\n    # between suffixes and UDLs in C++\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L43",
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
        index: 15557usize,
        id: "e557030eab1a0230",
        pattern: "\n        ^\n        (?P<major>(?:0|[1-9][0-9]*))\n        \\.\n        (?P<minor>(?:0|[1-9][0-9]*))\n        \\.\n        (?P<patch>(?:0|[1-9][0-9]*))\n        (\\-(?P<prerelease>\n            (?:0|[1-9A-Za-z-][0-9A-Za-z-]*)\n            (\\.(?:0|[1-9A-Za-z-][0-9A-Za-z-]*))*\n        ))?\n        (\\+(?P<build>\n            [0-9A-Za-z-]+\n            (\\.[0-9A-Za-z-]+)*\n        ))?\n        $\n        ",
        engine: "Python re",
        url: "https://github.com/jkang1643/GIS/blob/28f8317e8bea869da6fb56cd6e406e9d5a6506bf/venv/Lib/site-packages/pipenv/vendor/semver.py#L15",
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
];
mod measurements {
    use super::*;
    fn setup_native_196ebc692480282b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_196EBC692480282B,
        GROUP_NAME,
        "count_python_p_name_a_z0_196ebc692480282b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_196ebc692480282b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_196ebc692480282b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_196ebc692480282b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_196ebc692480282b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_196ebc692480282b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_196ebc692480282b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_196ebc692480282b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_196ebc692480282b)]
    #[bench::space_run(args = (8usize), setup = setup_native_196ebc692480282b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_196ebc692480282b)]
    #[bench::alternating(args = (10usize), setup = setup_native_196ebc692480282b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_196ebc692480282b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_196ebc692480282b)]
    fn native_196ebc692480282b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_196ebc692480282b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_196ebc692480282b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_196EBC692480282B,
        GROUP_NAME,
        "count_rust_p_name_a_z0_196ebc692480282b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_196ebc692480282b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_196ebc692480282b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_196ebc692480282b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_196ebc692480282b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_196ebc692480282b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_196ebc692480282b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_196ebc692480282b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_196ebc692480282b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_196ebc692480282b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_196ebc692480282b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_196ebc692480282b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_196ebc692480282b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_196ebc692480282b)]
    fn rust_196ebc692480282b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_196ebc692480282b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_196ebc692480282b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_196EBC692480282B,
        GROUP_NAME,
        "count_rust_p_name_a_z0_196ebc692480282b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_196ebc692480282b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_196ebc692480282b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_196ebc692480282b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_196ebc692480282b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_196ebc692480282b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_196ebc692480282b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_196ebc692480282b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_196ebc692480282b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_196ebc692480282b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_196ebc692480282b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_196ebc692480282b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_196ebc692480282b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_196ebc692480282b)]
    fn reference_196ebc692480282b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_196ebc692480282b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07001118c4825081(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07001118C4825081,
        GROUP_NAME,
        "count_rust_a_za_z_a_07001118c4825081"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07001118c4825081)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07001118c4825081)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07001118c4825081)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07001118c4825081)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07001118c4825081)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07001118c4825081)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07001118c4825081)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07001118c4825081)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07001118c4825081)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07001118c4825081)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07001118c4825081)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07001118c4825081)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07001118c4825081)]
    fn rust_07001118c4825081(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07001118c4825081"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07001118c4825081(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07001118C4825081,
        GROUP_NAME,
        "count_rust_a_za_z_a_07001118c4825081"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07001118c4825081)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07001118c4825081)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07001118c4825081)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07001118c4825081)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07001118c4825081)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07001118c4825081)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07001118c4825081)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07001118c4825081)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07001118c4825081)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07001118c4825081)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07001118c4825081)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07001118c4825081)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07001118c4825081)]
    fn reference_07001118c4825081(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07001118c4825081"
        );
        std::hint::black_box(result)
    }
    fn setup_native_490c5e3877dd2afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_490C5E3877DD2AFD,
        GROUP_NAME,
        "count_python_a_za_z0_9_490c5e3877dd2afd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::space_run(args = (8usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::alternating(args = (10usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_490c5e3877dd2afd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_490c5e3877dd2afd)]
    fn native_490c5e3877dd2afd(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_490c5e3877dd2afd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_490c5e3877dd2afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_490C5E3877DD2AFD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_490c5e3877dd2afd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_490c5e3877dd2afd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_490c5e3877dd2afd)]
    fn rust_490c5e3877dd2afd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_490c5e3877dd2afd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_490c5e3877dd2afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_490C5E3877DD2AFD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_490c5e3877dd2afd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_490c5e3877dd2afd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_490c5e3877dd2afd)]
    fn reference_490c5e3877dd2afd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_490c5e3877dd2afd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb441b1d02ef366c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB441B1D02EF366C,
        GROUP_NAME,
        "count_python_a_z0_9_a_bb441b1d02ef366c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb441b1d02ef366c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb441b1d02ef366c)]
    fn native_bb441b1d02ef366c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb441b1d02ef366c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb441b1d02ef366c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB441B1D02EF366C,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bb441b1d02ef366c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb441b1d02ef366c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb441b1d02ef366c)]
    fn rust_bb441b1d02ef366c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb441b1d02ef366c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb441b1d02ef366c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB441B1D02EF366C,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bb441b1d02ef366c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb441b1d02ef366c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb441b1d02ef366c)]
    fn reference_bb441b1d02ef366c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb441b1d02ef366c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1487fcba017bca07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1487FCBA017BCA07,
        GROUP_NAME,
        "count_python_a_z_a_z_1487fcba017bca07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1487fcba017bca07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1487fcba017bca07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1487fcba017bca07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1487fcba017bca07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1487fcba017bca07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1487fcba017bca07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1487fcba017bca07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1487fcba017bca07)]
    #[bench::space_run(args = (8usize), setup = setup_native_1487fcba017bca07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1487fcba017bca07)]
    #[bench::alternating(args = (10usize), setup = setup_native_1487fcba017bca07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1487fcba017bca07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1487fcba017bca07)]
    fn native_1487fcba017bca07(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1487fcba017bca07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1487fcba017bca07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1487FCBA017BCA07,
        GROUP_NAME,
        "count_rust_a_z_a_z_1487fcba017bca07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1487fcba017bca07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1487fcba017bca07)]
    fn rust_1487fcba017bca07(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1487fcba017bca07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1487fcba017bca07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1487FCBA017BCA07,
        GROUP_NAME,
        "count_rust_a_z_a_z_1487fcba017bca07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1487fcba017bca07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1487fcba017bca07)]
    fn reference_1487fcba017bca07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1487fcba017bca07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aed8129103490a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AED8129103490A1A,
        GROUP_NAME,
        "count_python_a_z0_9_a_aed8129103490a1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aed8129103490a1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aed8129103490a1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aed8129103490a1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aed8129103490a1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aed8129103490a1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aed8129103490a1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aed8129103490a1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aed8129103490a1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_aed8129103490a1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aed8129103490a1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_aed8129103490a1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aed8129103490a1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aed8129103490a1a)]
    fn native_aed8129103490a1a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aed8129103490a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aed8129103490a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AED8129103490A1A,
        GROUP_NAME,
        "count_rust_a_z0_9_a_aed8129103490a1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aed8129103490a1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aed8129103490a1a)]
    fn rust_aed8129103490a1a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aed8129103490a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aed8129103490a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AED8129103490A1A,
        GROUP_NAME,
        "count_rust_a_z0_9_a_aed8129103490a1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aed8129103490a1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aed8129103490a1a)]
    fn reference_aed8129103490a1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aed8129103490a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38d3bb60f1014480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38D3BB60F1014480,
        GROUP_NAME,
        "count_python_0_9_1_3_38d3bb60f1014480"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::space_run(args = (8usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::alternating(args = (10usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38d3bb60f1014480)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38d3bb60f1014480)]
    fn native_38d3bb60f1014480(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38d3bb60f1014480"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38d3bb60f1014480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38D3BB60F1014480,
        GROUP_NAME,
        "count_rust_0_9_1_3_38d3bb60f1014480"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38d3bb60f1014480)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38d3bb60f1014480)]
    fn rust_38d3bb60f1014480(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38d3bb60f1014480"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38d3bb60f1014480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38D3BB60F1014480,
        GROUP_NAME,
        "count_rust_0_9_1_3_38d3bb60f1014480"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38d3bb60f1014480)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38d3bb60f1014480)]
    fn reference_38d3bb60f1014480(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38d3bb60f1014480"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81ef8a4424d17cde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81EF8A4424D17CDE,
        GROUP_NAME,
        "count_python_a_za_z0_9_81ef8a4424d17cde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::space_run(args = (8usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::alternating(args = (10usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81ef8a4424d17cde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81ef8a4424d17cde)]
    fn native_81ef8a4424d17cde(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81ef8a4424d17cde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81ef8a4424d17cde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81EF8A4424D17CDE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_81ef8a4424d17cde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81ef8a4424d17cde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81ef8a4424d17cde)]
    fn rust_81ef8a4424d17cde(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81ef8a4424d17cde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81ef8a4424d17cde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81EF8A4424D17CDE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_81ef8a4424d17cde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81ef8a4424d17cde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81ef8a4424d17cde)]
    fn reference_81ef8a4424d17cde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81ef8a4424d17cde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8ccdc557f825f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8CCDC557F825F8F,
        GROUP_NAME,
        "count_python_a_za_z0_9_d8ccdc557f825f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8ccdc557f825f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8ccdc557f825f8f)]
    fn native_d8ccdc557f825f8f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8ccdc557f825f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8ccdc557f825f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8CCDC557F825F8F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d8ccdc557f825f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8ccdc557f825f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8ccdc557f825f8f)]
    fn rust_d8ccdc557f825f8f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8ccdc557f825f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8ccdc557f825f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8CCDC557F825F8F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d8ccdc557f825f8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8ccdc557f825f8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8ccdc557f825f8f)]
    fn reference_d8ccdc557f825f8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8ccdc557f825f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49463d76e4c5217a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49463D76E4C5217A,
        GROUP_NAME,
        "count_rust_v_p_safe_0_49463d76e4c5217a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49463d76e4c5217a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49463d76e4c5217a)]
    fn rust_49463d76e4c5217a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49463d76e4c5217a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49463d76e4c5217a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49463D76E4C5217A,
        GROUP_NAME,
        "count_rust_v_p_safe_0_49463d76e4c5217a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49463d76e4c5217a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49463d76e4c5217a)]
    fn reference_49463d76e4c5217a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49463d76e4c5217a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_debf70cb12d46a3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEBF70CB12D46A3D,
        GROUP_NAME,
        "count_python_a_za_z0_9_debf70cb12d46a3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_debf70cb12d46a3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_debf70cb12d46a3d)]
    fn native_debf70cb12d46a3d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_debf70cb12d46a3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_debf70cb12d46a3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEBF70CB12D46A3D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_debf70cb12d46a3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_debf70cb12d46a3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_debf70cb12d46a3d)]
    fn rust_debf70cb12d46a3d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_debf70cb12d46a3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_debf70cb12d46a3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEBF70CB12D46A3D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_debf70cb12d46a3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_debf70cb12d46a3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_debf70cb12d46a3d)]
    fn reference_debf70cb12d46a3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_debf70cb12d46a3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19018b737f011946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_19018B737F011946,
        GROUP_NAME,
        "count_python_timsim_a_z0_9_19018b737f011946"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_19018b737f011946)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19018b737f011946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19018b737f011946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19018b737f011946)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19018b737f011946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19018b737f011946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19018b737f011946)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19018b737f011946)]
    #[bench::space_run(args = (8usize), setup = setup_native_19018b737f011946)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19018b737f011946)]
    #[bench::alternating(args = (10usize), setup = setup_native_19018b737f011946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19018b737f011946)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19018b737f011946)]
    fn native_19018b737f011946(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19018b737f011946"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19018b737f011946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19018B737F011946,
        GROUP_NAME,
        "count_rust_timsim_a_z0_9_19018b737f011946"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19018b737f011946)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19018b737f011946)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19018b737f011946)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19018b737f011946)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19018b737f011946)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19018b737f011946)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19018b737f011946)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19018b737f011946)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19018b737f011946)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19018b737f011946)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19018b737f011946)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19018b737f011946)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19018b737f011946)]
    fn rust_19018b737f011946(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19018b737f011946"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19018b737f011946(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19018B737F011946,
        GROUP_NAME,
        "count_rust_timsim_a_z0_9_19018b737f011946"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19018b737f011946)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19018b737f011946)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19018b737f011946)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19018b737f011946)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19018b737f011946)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19018b737f011946)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19018b737f011946)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19018b737f011946)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19018b737f011946)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19018b737f011946)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19018b737f011946)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19018b737f011946)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19018b737f011946)]
    fn reference_19018b737f011946(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19018b737f011946"
        );
        std::hint::black_box(result)
    }
    fn setup_native_272eae35c24a0c55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_272EAE35C24A0C55,
        GROUP_NAME,
        "count_python_unsigned_and_or_long_272eae35c24a0c55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::space_run(args = (8usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::alternating(args = (10usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_272eae35c24a0c55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_272eae35c24a0c55)]
    fn native_272eae35c24a0c55(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_272eae35c24a0c55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_272eae35c24a0c55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_272EAE35C24A0C55,
        GROUP_NAME,
        "count_rust_unsigned_and_or_long_272eae35c24a0c55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_272eae35c24a0c55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_272eae35c24a0c55)]
    fn rust_272eae35c24a0c55(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_272eae35c24a0c55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_272eae35c24a0c55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_272EAE35C24A0C55,
        GROUP_NAME,
        "count_rust_unsigned_and_or_long_272eae35c24a0c55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_272eae35c24a0c55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_272eae35c24a0c55)]
    fn reference_272eae35c24a0c55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_272eae35c24a0c55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e557030eab1a0230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E557030EAB1A0230,
        GROUP_NAME,
        "count_python_p_major_0_1_e557030eab1a0230"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e557030eab1a0230)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e557030eab1a0230)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e557030eab1a0230)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e557030eab1a0230)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e557030eab1a0230)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e557030eab1a0230)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e557030eab1a0230)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e557030eab1a0230)]
    #[bench::space_run(args = (8usize), setup = setup_native_e557030eab1a0230)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e557030eab1a0230)]
    #[bench::alternating(args = (10usize), setup = setup_native_e557030eab1a0230)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e557030eab1a0230)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e557030eab1a0230)]
    fn native_e557030eab1a0230(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e557030eab1a0230"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e557030eab1a0230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E557030EAB1A0230,
        GROUP_NAME,
        "count_rust_p_major_0_1_e557030eab1a0230"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e557030eab1a0230)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e557030eab1a0230)]
    fn rust_e557030eab1a0230(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e557030eab1a0230"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e557030eab1a0230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E557030EAB1A0230,
        GROUP_NAME,
        "count_rust_p_major_0_1_e557030eab1a0230"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e557030eab1a0230)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e557030eab1a0230)]
    fn reference_e557030eab1a0230(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e557030eab1a0230"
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
                criterion::BenchmarkId::new(NATIVE_196EBC692480282B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_196ebc692480282b(regime);
                    bencher.iter(|| native_196ebc692480282b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_196EBC692480282B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_196ebc692480282b(regime);
                    bencher.iter(|| rust_196ebc692480282b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_196EBC692480282B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_196ebc692480282b(regime);
                    bencher.iter(|| reference_196ebc692480282b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07001118C4825081.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07001118c4825081(regime);
                    bencher.iter(|| rust_07001118c4825081(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07001118C4825081.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07001118c4825081(regime);
                    bencher.iter(|| reference_07001118c4825081(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_490C5E3877DD2AFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_490c5e3877dd2afd(regime);
                    bencher.iter(|| native_490c5e3877dd2afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_490C5E3877DD2AFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_490c5e3877dd2afd(regime);
                    bencher.iter(|| rust_490c5e3877dd2afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_490C5E3877DD2AFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_490c5e3877dd2afd(regime);
                    bencher.iter(|| reference_490c5e3877dd2afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB441B1D02EF366C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb441b1d02ef366c(regime);
                    bencher.iter(|| native_bb441b1d02ef366c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB441B1D02EF366C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb441b1d02ef366c(regime);
                    bencher.iter(|| rust_bb441b1d02ef366c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB441B1D02EF366C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb441b1d02ef366c(regime);
                    bencher.iter(|| reference_bb441b1d02ef366c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1487FCBA017BCA07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1487fcba017bca07(regime);
                    bencher.iter(|| native_1487fcba017bca07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1487FCBA017BCA07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1487fcba017bca07(regime);
                    bencher.iter(|| rust_1487fcba017bca07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1487FCBA017BCA07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1487fcba017bca07(regime);
                    bencher.iter(|| reference_1487fcba017bca07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AED8129103490A1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aed8129103490a1a(regime);
                    bencher.iter(|| native_aed8129103490a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AED8129103490A1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aed8129103490a1a(regime);
                    bencher.iter(|| rust_aed8129103490a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AED8129103490A1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aed8129103490a1a(regime);
                    bencher.iter(|| reference_aed8129103490a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38D3BB60F1014480.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38d3bb60f1014480(regime);
                    bencher.iter(|| native_38d3bb60f1014480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38D3BB60F1014480.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38d3bb60f1014480(regime);
                    bencher.iter(|| rust_38d3bb60f1014480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38D3BB60F1014480.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38d3bb60f1014480(regime);
                    bencher.iter(|| reference_38d3bb60f1014480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81EF8A4424D17CDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81ef8a4424d17cde(regime);
                    bencher.iter(|| native_81ef8a4424d17cde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81EF8A4424D17CDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81ef8a4424d17cde(regime);
                    bencher.iter(|| rust_81ef8a4424d17cde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81EF8A4424D17CDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81ef8a4424d17cde(regime);
                    bencher.iter(|| reference_81ef8a4424d17cde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8CCDC557F825F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8ccdc557f825f8f(regime);
                    bencher.iter(|| native_d8ccdc557f825f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8CCDC557F825F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8ccdc557f825f8f(regime);
                    bencher.iter(|| rust_d8ccdc557f825f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8CCDC557F825F8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8ccdc557f825f8f(regime);
                    bencher.iter(|| reference_d8ccdc557f825f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49463D76E4C5217A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49463d76e4c5217a(regime);
                    bencher.iter(|| rust_49463d76e4c5217a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49463D76E4C5217A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49463d76e4c5217a(regime);
                    bencher.iter(|| reference_49463d76e4c5217a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEBF70CB12D46A3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_debf70cb12d46a3d(regime);
                    bencher.iter(|| native_debf70cb12d46a3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEBF70CB12D46A3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_debf70cb12d46a3d(regime);
                    bencher.iter(|| rust_debf70cb12d46a3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEBF70CB12D46A3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_debf70cb12d46a3d(regime);
                    bencher.iter(|| reference_debf70cb12d46a3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19018B737F011946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19018b737f011946(regime);
                    bencher.iter(|| native_19018b737f011946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19018B737F011946.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19018b737f011946(regime);
                    bencher.iter(|| rust_19018b737f011946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19018B737F011946.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19018b737f011946(regime);
                    bencher.iter(|| reference_19018b737f011946(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_272EAE35C24A0C55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_272eae35c24a0c55(regime);
                    bencher.iter(|| native_272eae35c24a0c55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_272EAE35C24A0C55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_272eae35c24a0c55(regime);
                    bencher.iter(|| rust_272eae35c24a0c55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_272EAE35C24A0C55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_272eae35c24a0c55(regime);
                    bencher.iter(|| reference_272eae35c24a0c55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E557030EAB1A0230.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e557030eab1a0230(regime);
                    bencher.iter(|| native_e557030eab1a0230(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E557030EAB1A0230.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e557030eab1a0230(regime);
                    bencher.iter(|| rust_e557030eab1a0230(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E557030EAB1A0230.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e557030eab1a0230(regime);
                    bencher.iter(|| reference_e557030eab1a0230(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_196EBC692480282B , RUST_196EBC692480282B , REFERENCE_196EBC692480282B , RUST_07001118C4825081 , REFERENCE_07001118C4825081 , NATIVE_490C5E3877DD2AFD , RUST_490C5E3877DD2AFD , REFERENCE_490C5E3877DD2AFD , NATIVE_BB441B1D02EF366C , RUST_BB441B1D02EF366C , REFERENCE_BB441B1D02EF366C , NATIVE_1487FCBA017BCA07 , RUST_1487FCBA017BCA07 , REFERENCE_1487FCBA017BCA07 , NATIVE_AED8129103490A1A , RUST_AED8129103490A1A , REFERENCE_AED8129103490A1A , NATIVE_38D3BB60F1014480 , RUST_38D3BB60F1014480 , REFERENCE_38D3BB60F1014480 , NATIVE_81EF8A4424D17CDE , RUST_81EF8A4424D17CDE , REFERENCE_81EF8A4424D17CDE , NATIVE_D8CCDC557F825F8F , RUST_D8CCDC557F825F8F , REFERENCE_D8CCDC557F825F8F , RUST_49463D76E4C5217A , REFERENCE_49463D76E4C5217A , NATIVE_DEBF70CB12D46A3D , RUST_DEBF70CB12D46A3D , REFERENCE_DEBF70CB12D46A3D , NATIVE_19018B737F011946 , RUST_19018B737F011946 , REFERENCE_19018B737F011946 , NATIVE_272EAE35C24A0C55 , RUST_272EAE35C24A0C55 , REFERENCE_272EAE35C24A0C55 , NATIVE_E557030EAB1A0230 , RUST_E557030EAB1A0230 , REFERENCE_E557030EAB1A0230] , } , } ,);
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
