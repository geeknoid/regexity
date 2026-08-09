//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_001";
regexity::regex!(
    Native0,
    "(?P<major>\\d+).(?P<minor>\\d+).(?P<patch>\\d+)(?P<rest>.*)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?P<major>\\d+).(?P<minor>\\d+).(?P<patch>\\d+)(?P<rest>.*)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\s+):param (.+?):", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\s+):param (.+?):", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\d+)x(\\d+)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\d+)x(\\d+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\d+) (\\w+)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\d+) (\\w+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?P<episode>\\d+)\\. (?P<title>.+)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?P<episode>\\d+)\\. (?P<title>.+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([^*]+)\\*(\\d+)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([^*]+)\\*(\\d+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(\\d+)x(\\d+)\\+(-?\\d+)\\+(-?\\d+)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\d+)x(\\d+)\\+(-?\\d+)\\+(-?\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\d+)-(\\d+)-(\\d+)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\d+)-(\\d+)-(\\d+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?P<user>\\S+)/(?P<repo>\\S+)#(?P<ticket>\\d+)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?P<user>\\S+)/(?P<repo>\\S+)#(?P<ticket>\\d+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(.+)_(\\d+)_(\\d+)_(.+)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(.+)_(\\d+)_(\\d+)_(.+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(\\d+),(\\d+),(\\d+),(\\d+),(\\d+),(\\d+)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(\\d+),(\\d+),(\\d+),(\\d+),(\\d+),(\\d+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "([^ ]+) ([^ ]+) HTTP/(\\d+)\\.(\\d+)\n",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "([^ ]+) ([^ ]+) HTTP/(\\d+)\\.(\\d+)\n",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(.+)\\[(.+)\\]", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(.+)\\[(.+)\\]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "([^:]+):(.*)\n", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "([^:]+):(.*)\n", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(\\d+)\\.norm2\\.", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(\\d+)\\.norm2\\.", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(\\d+)\\.norm\\.", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(\\d+)\\.norm\\.", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(\\S+)\\.attention\\.output\\.dense\\.weight",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(\\S+)\\.attention\\.output\\.dense\\.weight",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "([\\w!#$%&'*+\\-.^`|~]+)=", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "([\\w!#$%&'*+\\-.^`|~]+)=", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?P<schema>.+)://.*", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?P<schema>.+)://.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(\\d{1,2}):(\\d{1,2}):(\\d{1,2})",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(\\d{1,2}):(\\d{1,2}):(\\d{1,2})", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "([\\w ]*?) *<(.*)> *", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "([\\w ]*?) *<(.*)> *", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(.*?)\\{(.+?)\\}(.*)", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(.*?)\\{(.+?)\\}(.*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(.*?)-\\d{5}-of-\\d{5}", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(.*?)-\\d{5}-of-\\d{5}", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(.*)( COLLATE .*)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(.*)( COLLATE .*)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(.*) ([(][^()]*[)])", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(.*) ([(][^()]*[)])", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(\\w*)\\[(\\d+)\\]", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(\\w*)\\[(\\d+)\\]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(\\w*)=(\\w*)", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(\\w*)=(\\w*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?P<title>[^<]*)<[^>]+>(?P<series>[^<]*)",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?P<title>[^<]*)<[^>]+>(?P<series>[^<]*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(.)([A-Z][a-z]+)", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(.)([A-Z][a-z]+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "([^\n])(\n#+ .+?\n)", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "([^\n])(\n#+ .+?\n)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[a-zA-Z][-_.a-zA-Z0-9]*\\s*", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[a-zA-Z][-_.a-zA-Z0-9]*\\s*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1402usize,
        id: "0e55f3357f5b55be",
        pattern: "(?P<major>\\d+).(?P<minor>\\d+).(?P<patch>\\d+)(?P<rest>.*)",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/_version.py#L13",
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
        index: 2834usize,
        id: "8cd87c40d1fdcf20",
        pattern: "(\\s+):param (.+?):",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/langhelpers.py#L2324",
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
        index: 2758usize,
        id: "3917242a2707c6bf",
        pattern: "(\\d+)x(\\d+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/aol.py#L110",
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
        index: 2723usize,
        id: "743dae0776a3866e",
        pattern: "(\\d+) (\\w+)",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/pytester.py#L515",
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
        index: 1395usize,
        id: "8ec5efeca98393e2",
        pattern: "(?P<episode>\\d+)\\. (?P<title>.+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/cbc.py#L574",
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
        index: 2470usize,
        id: "e4a8073f9a031b7f",
        pattern: "([^*]+)\\*(\\d+)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/conv_template.py#L142",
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
        index: 2759usize,
        id: "97c7b691ccccb645",
        pattern: "(\\d+)x(\\d+)\\+(-?\\d+)\\+(-?\\d+)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/editor.py#L1074",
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
        index: 2735usize,
        id: "4b0f154819775633",
        pattern: "(\\d+)-(\\d+)-(\\d+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/base.py#L1263",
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
        index: 2743usize,
        id: "56e0b7bccdc8149f",
        pattern: "(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/contrib/gis/db/backends/postgis/operations.py#L379",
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
        index: 1419usize,
        id: "ae033862e0038e93",
        pattern: "(?P<user>\\S+)/(?P<repo>\\S+)#(?P<ticket>\\d+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/backport/backport_of_line_adder.py#L27",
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
        index: 718usize,
        id: "c2ae75859cdfaad2",
        pattern: "(.+)_(\\d+)_(\\d+)_(.+)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/utils/compatibility_tags.py#L20",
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
        index: 2733usize,
        id: "f47c55f34a682b7b",
        pattern: "(\\d+),(\\d+),(\\d+),(\\d+),(\\d+),(\\d+)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/ftplib.py#L821",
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
        index: 15273usize,
        id: "3ea64861c5d6854e",
        pattern: "([^ ]+) ([^ ]+) HTTP/(\\d+)\\.(\\d+)\n",
        engine: "Python re",
        url: "https://github.com/qqkstar/curl/blob/d0623f856c54f176bddc3cc51077fa0053e569ed/tests/http_pipe.py#L76",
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
        index: 711usize,
        id: "0a0bdb5cd49bb5fb",
        pattern: "(.+)\\[(.+)\\]",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/orm/clsregistry.py#L519",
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
        index: 15272usize,
        id: "14906e0684c884b2",
        pattern: "([^:]+):(.*)\n",
        engine: "Python re",
        url: "https://github.com/qqkstar/curl/blob/d0623f856c54f176bddc3cc51077fa0053e569ed/tests/http_pipe.py#L75",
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
        index: 2749usize,
        id: "0d2d13f57fd3912d",
        pattern: "(\\d+)\\.norm2\\.",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bamba/convert_mamba_ssm_checkpoint.py#L49",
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
        index: 2750usize,
        id: "65a4c430d1eaf455",
        pattern: "(\\d+)\\.norm\\.",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bamba/convert_mamba_ssm_checkpoint.py#L48",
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
        index: 2660usize,
        id: "830eab3953b5d8c4",
        pattern: "(\\S+)\\.attention\\.output\\.dense\\.weight",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bert/convert_bert_original_tf2_checkpoint_to_pytorch.py#L196",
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
        index: 2438usize,
        id: "b182de1572b3a213",
        pattern: "([\\w!#$%&'*+\\-.^`|~]+)=",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/http.py#L538",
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
        index: 1414usize,
        id: "63d3f6890783aa09",
        pattern: "(?P<schema>.+)://.*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/__init__.py#L18",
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
        index: 2779usize,
        id: "ca26745b1bb98057",
        pattern: "(\\d{1,2}):(\\d{1,2}):(\\d{1,2})",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/cookiejar.py#L54",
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
        index: 2436usize,
        id: "49f2d25bee8dbd37",
        pattern: "([\\w ]*?) *<(.*)> *",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/v1/networks.py#L704",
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
        index: 14973usize,
        id: "efffe443263caa1d",
        pattern: "(.*?)\\{(.+?)\\}(.*)",
        engine: "Python re",
        url: "https://github.com/yoosif0/arabic-tacotron-tts/blob/fc4a25f429a8ba4985adb254ede9e5399d3a1336/text/__init__.py#L11",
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
        index: 668usize,
        id: "6d0638fe04beb97b",
        pattern: "(.*?)-\\d{5}-of-\\d{5}",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_utils.py#L3543",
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
        index: 639usize,
        id: "af8da3e0086b28f3",
        pattern: "(.*)( COLLATE .*)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L2978",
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
        index: 633usize,
        id: "08ffe2a22ea9e13f",
        pattern: "(.*) ([(][^()]*[)])",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/environment/adapters/indexentries.py#L58",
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
        index: 2848usize,
        id: "42891fbb3239396d",
        pattern: "(\\w*)\\[(\\d+)\\]",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/endpoint_provider.py#L45",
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
        index: 2847usize,
        id: "cc00d740bf78145e",
        pattern: "(\\w*)=(\\w*)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/conv_template.py#L159",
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
        index: 1416usize,
        id: "ba2b3fa2f010b681",
        pattern: "(?P<title>[^<]*)<[^>]+>(?P<series>[^<]*)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bpb.py#L103",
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
        index: 629usize,
        id: "234a6870eb4ee86e",
        pattern: "(.)([A-Z][a-z]+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/common/dict_transformations.py#L106",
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
        index: 2457usize,
        id: "da35d0ac7badd46f",
        pattern: "([^\n])(\n#+ .+?\n)",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/release/prepare.py#L81",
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
        index: 6174usize,
        id: "4701b304d45edece",
        pattern: "[a-zA-Z][-_.a-zA-Z0-9]*\\s*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_markupbase.py#L10",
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
    fn setup_native_0e55f3357f5b55be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E55F3357F5B55BE,
        GROUP_NAME,
        "count_python_p_major_d_p_0e55f3357f5b55be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e55f3357f5b55be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e55f3357f5b55be)]
    fn native_0e55f3357f5b55be(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e55f3357f5b55be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e55f3357f5b55be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E55F3357F5B55BE,
        GROUP_NAME,
        "count_rust_p_major_d_p_0e55f3357f5b55be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e55f3357f5b55be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e55f3357f5b55be)]
    fn rust_0e55f3357f5b55be(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e55f3357f5b55be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e55f3357f5b55be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E55F3357F5B55BE,
        GROUP_NAME,
        "count_rust_p_major_d_p_0e55f3357f5b55be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e55f3357f5b55be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e55f3357f5b55be)]
    fn reference_0e55f3357f5b55be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e55f3357f5b55be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cd87c40d1fdcf20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CD87C40D1FDCF20,
        GROUP_NAME,
        "count_python_s_param_8cd87c40d1fdcf20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cd87c40d1fdcf20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cd87c40d1fdcf20)]
    fn native_8cd87c40d1fdcf20(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cd87c40d1fdcf20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cd87c40d1fdcf20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CD87C40D1FDCF20,
        GROUP_NAME,
        "count_rust_s_param_8cd87c40d1fdcf20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cd87c40d1fdcf20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cd87c40d1fdcf20)]
    fn rust_8cd87c40d1fdcf20(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cd87c40d1fdcf20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cd87c40d1fdcf20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CD87C40D1FDCF20,
        GROUP_NAME,
        "count_rust_s_param_8cd87c40d1fdcf20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cd87c40d1fdcf20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cd87c40d1fdcf20)]
    fn reference_8cd87c40d1fdcf20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cd87c40d1fdcf20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3917242a2707c6bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3917242A2707C6BF,
        GROUP_NAME,
        "count_python_d_x_d_3917242a2707c6bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3917242a2707c6bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3917242a2707c6bf)]
    fn native_3917242a2707c6bf(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3917242a2707c6bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3917242a2707c6bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3917242A2707C6BF, GROUP_NAME, "count_rust_d_x_d_3917242a2707c6bf")]
    #[bench::empty(args = (0usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3917242a2707c6bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3917242a2707c6bf)]
    fn rust_3917242a2707c6bf(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3917242a2707c6bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3917242a2707c6bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3917242A2707C6BF,
        GROUP_NAME,
        "count_rust_d_x_d_3917242a2707c6bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3917242a2707c6bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3917242a2707c6bf)]
    fn reference_3917242a2707c6bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3917242a2707c6bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_743dae0776a3866e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_743DAE0776A3866E,
        GROUP_NAME,
        "count_python_d_w_743dae0776a3866e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_743dae0776a3866e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_743dae0776a3866e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_743dae0776a3866e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_743dae0776a3866e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_743dae0776a3866e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_743dae0776a3866e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_743dae0776a3866e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_743dae0776a3866e)]
    #[bench::space_run(args = (8usize), setup = setup_native_743dae0776a3866e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_743dae0776a3866e)]
    #[bench::alternating(args = (10usize), setup = setup_native_743dae0776a3866e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_743dae0776a3866e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_743dae0776a3866e)]
    fn native_743dae0776a3866e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_743dae0776a3866e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_743dae0776a3866e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_743DAE0776A3866E, GROUP_NAME, "count_rust_d_w_743dae0776a3866e")]
    #[bench::empty(args = (0usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_743dae0776a3866e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_743dae0776a3866e)]
    fn rust_743dae0776a3866e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_743dae0776a3866e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_743dae0776a3866e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_743DAE0776A3866E,
        GROUP_NAME,
        "count_rust_d_w_743dae0776a3866e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_743dae0776a3866e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_743dae0776a3866e)]
    fn reference_743dae0776a3866e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_743dae0776a3866e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ec5efeca98393e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EC5EFECA98393E2,
        GROUP_NAME,
        "count_python_p_episode_d_p_8ec5efeca98393e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ec5efeca98393e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ec5efeca98393e2)]
    fn native_8ec5efeca98393e2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ec5efeca98393e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ec5efeca98393e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EC5EFECA98393E2,
        GROUP_NAME,
        "count_rust_p_episode_d_p_8ec5efeca98393e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ec5efeca98393e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ec5efeca98393e2)]
    fn rust_8ec5efeca98393e2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ec5efeca98393e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ec5efeca98393e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EC5EFECA98393E2,
        GROUP_NAME,
        "count_rust_p_episode_d_p_8ec5efeca98393e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ec5efeca98393e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ec5efeca98393e2)]
    fn reference_8ec5efeca98393e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ec5efeca98393e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4a8073f9a031b7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E4A8073F9A031B7F, GROUP_NAME, "count_python_d_e4a8073f9a031b7f")]
    #[bench::empty(args = (0usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4a8073f9a031b7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4a8073f9a031b7f)]
    fn native_e4a8073f9a031b7f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4a8073f9a031b7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4a8073f9a031b7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4A8073F9A031B7F, GROUP_NAME, "count_rust_d_e4a8073f9a031b7f")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4a8073f9a031b7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4a8073f9a031b7f)]
    fn rust_e4a8073f9a031b7f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4a8073f9a031b7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4a8073f9a031b7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4A8073F9A031B7F,
        GROUP_NAME,
        "count_rust_d_e4a8073f9a031b7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4a8073f9a031b7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4a8073f9a031b7f)]
    fn reference_e4a8073f9a031b7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4a8073f9a031b7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97c7b691ccccb645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97C7B691CCCCB645,
        GROUP_NAME,
        "count_python_d_x_d_d_97c7b691ccccb645"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::space_run(args = (8usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::alternating(args = (10usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97c7b691ccccb645)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97c7b691ccccb645)]
    fn native_97c7b691ccccb645(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97c7b691ccccb645"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97c7b691ccccb645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97C7B691CCCCB645,
        GROUP_NAME,
        "count_rust_d_x_d_d_97c7b691ccccb645"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97c7b691ccccb645)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97c7b691ccccb645)]
    fn rust_97c7b691ccccb645(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97c7b691ccccb645"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97c7b691ccccb645(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97C7B691CCCCB645,
        GROUP_NAME,
        "count_rust_d_x_d_d_97c7b691ccccb645"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97c7b691ccccb645)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97c7b691ccccb645)]
    fn reference_97c7b691ccccb645(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97c7b691ccccb645"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b0f154819775633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B0F154819775633,
        GROUP_NAME,
        "count_python_d_d_d_4b0f154819775633"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b0f154819775633)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b0f154819775633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b0f154819775633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b0f154819775633)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b0f154819775633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b0f154819775633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b0f154819775633)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b0f154819775633)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b0f154819775633)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b0f154819775633)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b0f154819775633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b0f154819775633)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b0f154819775633)]
    fn native_4b0f154819775633(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b0f154819775633"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b0f154819775633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4B0F154819775633, GROUP_NAME, "count_rust_d_d_d_4b0f154819775633")]
    #[bench::empty(args = (0usize), setup = setup_rust_4b0f154819775633)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b0f154819775633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b0f154819775633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b0f154819775633)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b0f154819775633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b0f154819775633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b0f154819775633)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b0f154819775633)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b0f154819775633)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b0f154819775633)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b0f154819775633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b0f154819775633)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b0f154819775633)]
    fn rust_4b0f154819775633(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b0f154819775633"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b0f154819775633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B0F154819775633,
        GROUP_NAME,
        "count_rust_d_d_d_4b0f154819775633"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b0f154819775633)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b0f154819775633)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b0f154819775633)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b0f154819775633)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b0f154819775633)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b0f154819775633)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b0f154819775633)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b0f154819775633)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b0f154819775633)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b0f154819775633)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b0f154819775633)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b0f154819775633)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b0f154819775633)]
    fn reference_4b0f154819775633(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b0f154819775633"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56e0b7bccdc8149f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56E0B7BCCDC8149F,
        GROUP_NAME,
        "count_python_d_d_d_56e0b7bccdc8149f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::space_run(args = (8usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::alternating(args = (10usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56e0b7bccdc8149f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56e0b7bccdc8149f)]
    fn native_56e0b7bccdc8149f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56e0b7bccdc8149f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56e0b7bccdc8149f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_56E0B7BCCDC8149F, GROUP_NAME, "count_rust_d_d_d_56e0b7bccdc8149f")]
    #[bench::empty(args = (0usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56e0b7bccdc8149f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56e0b7bccdc8149f)]
    fn rust_56e0b7bccdc8149f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56e0b7bccdc8149f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56e0b7bccdc8149f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56E0B7BCCDC8149F,
        GROUP_NAME,
        "count_rust_d_d_d_56e0b7bccdc8149f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56e0b7bccdc8149f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56e0b7bccdc8149f)]
    fn reference_56e0b7bccdc8149f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56e0b7bccdc8149f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae033862e0038e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE033862E0038E93,
        GROUP_NAME,
        "count_python_p_user_s_p_ae033862e0038e93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae033862e0038e93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae033862e0038e93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae033862e0038e93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae033862e0038e93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae033862e0038e93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae033862e0038e93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae033862e0038e93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae033862e0038e93)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae033862e0038e93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae033862e0038e93)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae033862e0038e93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae033862e0038e93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae033862e0038e93)]
    fn native_ae033862e0038e93(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae033862e0038e93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae033862e0038e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE033862E0038E93,
        GROUP_NAME,
        "count_rust_p_user_s_p_ae033862e0038e93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae033862e0038e93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae033862e0038e93)]
    fn rust_ae033862e0038e93(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae033862e0038e93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae033862e0038e93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE033862E0038E93,
        GROUP_NAME,
        "count_rust_p_user_s_p_ae033862e0038e93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae033862e0038e93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae033862e0038e93)]
    fn reference_ae033862e0038e93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae033862e0038e93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2ae75859cdfaad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2AE75859CDFAAD2,
        GROUP_NAME,
        "count_python_d_d_c2ae75859cdfaad2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2ae75859cdfaad2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2ae75859cdfaad2)]
    fn native_c2ae75859cdfaad2(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2ae75859cdfaad2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2ae75859cdfaad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C2AE75859CDFAAD2, GROUP_NAME, "count_rust_d_d_c2ae75859cdfaad2")]
    #[bench::empty(args = (0usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2ae75859cdfaad2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2ae75859cdfaad2)]
    fn rust_c2ae75859cdfaad2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2ae75859cdfaad2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2ae75859cdfaad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2AE75859CDFAAD2,
        GROUP_NAME,
        "count_rust_d_d_c2ae75859cdfaad2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2ae75859cdfaad2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2ae75859cdfaad2)]
    fn reference_c2ae75859cdfaad2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2ae75859cdfaad2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f47c55f34a682b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F47C55F34A682B7B,
        GROUP_NAME,
        "count_python_d_d_d_d_f47c55f34a682b7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f47c55f34a682b7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f47c55f34a682b7b)]
    fn native_f47c55f34a682b7b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f47c55f34a682b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f47c55f34a682b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F47C55F34A682B7B,
        GROUP_NAME,
        "count_rust_d_d_d_d_f47c55f34a682b7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f47c55f34a682b7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f47c55f34a682b7b)]
    fn rust_f47c55f34a682b7b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f47c55f34a682b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f47c55f34a682b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F47C55F34A682B7B,
        GROUP_NAME,
        "count_rust_d_d_d_d_f47c55f34a682b7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f47c55f34a682b7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f47c55f34a682b7b)]
    fn reference_f47c55f34a682b7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f47c55f34a682b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ea64861c5d6854e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3EA64861C5D6854E,
        GROUP_NAME,
        "count_python_http_d_d_3ea64861c5d6854e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ea64861c5d6854e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ea64861c5d6854e)]
    fn native_3ea64861c5d6854e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ea64861c5d6854e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ea64861c5d6854e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EA64861C5D6854E,
        GROUP_NAME,
        "count_rust_http_d_d_3ea64861c5d6854e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ea64861c5d6854e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ea64861c5d6854e)]
    fn rust_3ea64861c5d6854e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ea64861c5d6854e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ea64861c5d6854e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EA64861C5D6854E,
        GROUP_NAME,
        "count_rust_http_d_d_3ea64861c5d6854e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ea64861c5d6854e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ea64861c5d6854e)]
    fn reference_3ea64861c5d6854e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ea64861c5d6854e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a0bdb5cd49bb5fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A0BDB5CD49BB5FB,
        GROUP_NAME,
        "count_python_pattern_0a0bdb5cd49bb5fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a0bdb5cd49bb5fb)]
    fn native_0a0bdb5cd49bb5fb(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a0bdb5cd49bb5fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a0bdb5cd49bb5fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A0BDB5CD49BB5FB,
        GROUP_NAME,
        "count_rust_pattern_0a0bdb5cd49bb5fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a0bdb5cd49bb5fb)]
    fn rust_0a0bdb5cd49bb5fb(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a0bdb5cd49bb5fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a0bdb5cd49bb5fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A0BDB5CD49BB5FB,
        GROUP_NAME,
        "count_rust_pattern_0a0bdb5cd49bb5fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a0bdb5cd49bb5fb)]
    fn reference_0a0bdb5cd49bb5fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a0bdb5cd49bb5fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14906e0684c884b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14906E0684C884B2,
        GROUP_NAME,
        "count_python_pattern_14906e0684c884b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14906e0684c884b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14906e0684c884b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14906e0684c884b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14906e0684c884b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14906e0684c884b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14906e0684c884b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14906e0684c884b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14906e0684c884b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_14906e0684c884b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14906e0684c884b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_14906e0684c884b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14906e0684c884b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14906e0684c884b2)]
    fn native_14906e0684c884b2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14906e0684c884b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14906e0684c884b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14906E0684C884B2,
        GROUP_NAME,
        "count_rust_pattern_14906e0684c884b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14906e0684c884b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14906e0684c884b2)]
    fn rust_14906e0684c884b2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14906e0684c884b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14906e0684c884b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14906E0684C884B2,
        GROUP_NAME,
        "count_rust_pattern_14906e0684c884b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14906e0684c884b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14906e0684c884b2)]
    fn reference_14906e0684c884b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14906e0684c884b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d2d13f57fd3912d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D2D13F57FD3912D,
        GROUP_NAME,
        "count_python_d_norm2_0d2d13f57fd3912d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d2d13f57fd3912d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d2d13f57fd3912d)]
    fn native_0d2d13f57fd3912d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d2d13f57fd3912d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d2d13f57fd3912d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D2D13F57FD3912D,
        GROUP_NAME,
        "count_rust_d_norm2_0d2d13f57fd3912d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d2d13f57fd3912d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d2d13f57fd3912d)]
    fn rust_0d2d13f57fd3912d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d2d13f57fd3912d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d2d13f57fd3912d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D2D13F57FD3912D,
        GROUP_NAME,
        "count_rust_d_norm2_0d2d13f57fd3912d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d2d13f57fd3912d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d2d13f57fd3912d)]
    fn reference_0d2d13f57fd3912d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d2d13f57fd3912d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65a4c430d1eaf455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65A4C430D1EAF455,
        GROUP_NAME,
        "count_python_d_norm_65a4c430d1eaf455"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::space_run(args = (8usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::alternating(args = (10usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65a4c430d1eaf455)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65a4c430d1eaf455)]
    fn native_65a4c430d1eaf455(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65a4c430d1eaf455"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65a4c430d1eaf455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65A4C430D1EAF455,
        GROUP_NAME,
        "count_rust_d_norm_65a4c430d1eaf455"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65a4c430d1eaf455)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65a4c430d1eaf455)]
    fn rust_65a4c430d1eaf455(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65a4c430d1eaf455"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65a4c430d1eaf455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65A4C430D1EAF455,
        GROUP_NAME,
        "count_rust_d_norm_65a4c430d1eaf455"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65a4c430d1eaf455)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65a4c430d1eaf455)]
    fn reference_65a4c430d1eaf455(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65a4c430d1eaf455"
        );
        std::hint::black_box(result)
    }
    fn setup_native_830eab3953b5d8c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_830EAB3953B5D8C4,
        GROUP_NAME,
        "count_python_s_attention_output_dense_830eab3953b5d8c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_830eab3953b5d8c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_830eab3953b5d8c4)]
    fn native_830eab3953b5d8c4(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_830eab3953b5d8c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_830eab3953b5d8c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_830EAB3953B5D8C4,
        GROUP_NAME,
        "count_rust_s_attention_output_dense_830eab3953b5d8c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_830eab3953b5d8c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_830eab3953b5d8c4)]
    fn rust_830eab3953b5d8c4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_830eab3953b5d8c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_830eab3953b5d8c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_830EAB3953B5D8C4,
        GROUP_NAME,
        "count_rust_s_attention_output_dense_830eab3953b5d8c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_830eab3953b5d8c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_830eab3953b5d8c4)]
    fn reference_830eab3953b5d8c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_830eab3953b5d8c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b182de1572b3a213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B182DE1572B3A213, GROUP_NAME, "count_python_w_b182de1572b3a213")]
    #[bench::empty(args = (0usize), setup = setup_native_b182de1572b3a213)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b182de1572b3a213)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b182de1572b3a213)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b182de1572b3a213)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b182de1572b3a213)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b182de1572b3a213)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b182de1572b3a213)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b182de1572b3a213)]
    #[bench::space_run(args = (8usize), setup = setup_native_b182de1572b3a213)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b182de1572b3a213)]
    #[bench::alternating(args = (10usize), setup = setup_native_b182de1572b3a213)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b182de1572b3a213)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b182de1572b3a213)]
    fn native_b182de1572b3a213(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b182de1572b3a213"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b182de1572b3a213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B182DE1572B3A213, GROUP_NAME, "count_rust_w_b182de1572b3a213")]
    #[bench::empty(args = (0usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b182de1572b3a213)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b182de1572b3a213)]
    fn rust_b182de1572b3a213(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b182de1572b3a213"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b182de1572b3a213(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B182DE1572B3A213,
        GROUP_NAME,
        "count_rust_w_b182de1572b3a213"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b182de1572b3a213)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b182de1572b3a213)]
    fn reference_b182de1572b3a213(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b182de1572b3a213"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63d3f6890783aa09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63D3F6890783AA09,
        GROUP_NAME,
        "count_python_p_schema_63d3f6890783aa09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::space_run(args = (8usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::alternating(args = (10usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63d3f6890783aa09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63d3f6890783aa09)]
    fn native_63d3f6890783aa09(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63d3f6890783aa09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63d3f6890783aa09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63D3F6890783AA09,
        GROUP_NAME,
        "count_rust_p_schema_63d3f6890783aa09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63d3f6890783aa09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63d3f6890783aa09)]
    fn rust_63d3f6890783aa09(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63d3f6890783aa09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63d3f6890783aa09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63D3F6890783AA09,
        GROUP_NAME,
        "count_rust_p_schema_63d3f6890783aa09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63d3f6890783aa09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63d3f6890783aa09)]
    fn reference_63d3f6890783aa09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63d3f6890783aa09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca26745b1bb98057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA26745B1BB98057,
        GROUP_NAME,
        "count_python_d_1_2_d_ca26745b1bb98057"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca26745b1bb98057)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca26745b1bb98057)]
    fn native_ca26745b1bb98057(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca26745b1bb98057"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca26745b1bb98057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA26745B1BB98057,
        GROUP_NAME,
        "count_rust_d_1_2_d_ca26745b1bb98057"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca26745b1bb98057)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca26745b1bb98057)]
    fn rust_ca26745b1bb98057(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca26745b1bb98057"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca26745b1bb98057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA26745B1BB98057,
        GROUP_NAME,
        "count_rust_d_1_2_d_ca26745b1bb98057"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca26745b1bb98057)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca26745b1bb98057)]
    fn reference_ca26745b1bb98057(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca26745b1bb98057"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49f2d25bee8dbd37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_49F2D25BEE8DBD37, GROUP_NAME, "count_python_w_49f2d25bee8dbd37")]
    #[bench::empty(args = (0usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::space_run(args = (8usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::alternating(args = (10usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49f2d25bee8dbd37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49f2d25bee8dbd37)]
    fn native_49f2d25bee8dbd37(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49f2d25bee8dbd37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49f2d25bee8dbd37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_49F2D25BEE8DBD37, GROUP_NAME, "count_rust_w_49f2d25bee8dbd37")]
    #[bench::empty(args = (0usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49f2d25bee8dbd37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49f2d25bee8dbd37)]
    fn rust_49f2d25bee8dbd37(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49f2d25bee8dbd37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49f2d25bee8dbd37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49F2D25BEE8DBD37,
        GROUP_NAME,
        "count_rust_w_49f2d25bee8dbd37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49f2d25bee8dbd37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49f2d25bee8dbd37)]
    fn reference_49f2d25bee8dbd37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49f2d25bee8dbd37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efffe443263caa1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFFFE443263CAA1D,
        GROUP_NAME,
        "count_python_pattern_efffe443263caa1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efffe443263caa1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efffe443263caa1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efffe443263caa1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efffe443263caa1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efffe443263caa1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efffe443263caa1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efffe443263caa1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efffe443263caa1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_efffe443263caa1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efffe443263caa1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_efffe443263caa1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efffe443263caa1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efffe443263caa1d)]
    fn native_efffe443263caa1d(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efffe443263caa1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efffe443263caa1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFFFE443263CAA1D,
        GROUP_NAME,
        "count_rust_pattern_efffe443263caa1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efffe443263caa1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efffe443263caa1d)]
    fn rust_efffe443263caa1d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efffe443263caa1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efffe443263caa1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFFFE443263CAA1D,
        GROUP_NAME,
        "count_rust_pattern_efffe443263caa1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efffe443263caa1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efffe443263caa1d)]
    fn reference_efffe443263caa1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efffe443263caa1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d0638fe04beb97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D0638FE04BEB97B,
        GROUP_NAME,
        "count_python_d_5_of_d_6d0638fe04beb97b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d0638fe04beb97b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d0638fe04beb97b)]
    fn native_6d0638fe04beb97b(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d0638fe04beb97b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d0638fe04beb97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D0638FE04BEB97B,
        GROUP_NAME,
        "count_rust_d_5_of_d_6d0638fe04beb97b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d0638fe04beb97b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d0638fe04beb97b)]
    fn rust_6d0638fe04beb97b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d0638fe04beb97b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d0638fe04beb97b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D0638FE04BEB97B,
        GROUP_NAME,
        "count_rust_d_5_of_d_6d0638fe04beb97b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d0638fe04beb97b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d0638fe04beb97b)]
    fn reference_6d0638fe04beb97b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d0638fe04beb97b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af8da3e0086b28f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF8DA3E0086B28F3,
        GROUP_NAME,
        "count_python_collate_af8da3e0086b28f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af8da3e0086b28f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af8da3e0086b28f3)]
    fn native_af8da3e0086b28f3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af8da3e0086b28f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af8da3e0086b28f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF8DA3E0086B28F3,
        GROUP_NAME,
        "count_rust_collate_af8da3e0086b28f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af8da3e0086b28f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af8da3e0086b28f3)]
    fn rust_af8da3e0086b28f3(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af8da3e0086b28f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af8da3e0086b28f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF8DA3E0086B28F3,
        GROUP_NAME,
        "count_rust_collate_af8da3e0086b28f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af8da3e0086b28f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af8da3e0086b28f3)]
    fn reference_af8da3e0086b28f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af8da3e0086b28f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08ffe2a22ea9e13f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08FFE2A22EA9E13F,
        GROUP_NAME,
        "count_python_pattern_08ffe2a22ea9e13f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::space_run(args = (8usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::alternating(args = (10usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08ffe2a22ea9e13f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08ffe2a22ea9e13f)]
    fn native_08ffe2a22ea9e13f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08ffe2a22ea9e13f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08ffe2a22ea9e13f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08FFE2A22EA9E13F,
        GROUP_NAME,
        "count_rust_pattern_08ffe2a22ea9e13f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08ffe2a22ea9e13f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08ffe2a22ea9e13f)]
    fn rust_08ffe2a22ea9e13f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08ffe2a22ea9e13f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08ffe2a22ea9e13f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08FFE2A22EA9E13F,
        GROUP_NAME,
        "count_rust_pattern_08ffe2a22ea9e13f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08ffe2a22ea9e13f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08ffe2a22ea9e13f)]
    fn reference_08ffe2a22ea9e13f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08ffe2a22ea9e13f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42891fbb3239396d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42891FBB3239396D,
        GROUP_NAME,
        "count_python_w_d_42891fbb3239396d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42891fbb3239396d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42891fbb3239396d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42891fbb3239396d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42891fbb3239396d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42891fbb3239396d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42891fbb3239396d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42891fbb3239396d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42891fbb3239396d)]
    #[bench::space_run(args = (8usize), setup = setup_native_42891fbb3239396d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42891fbb3239396d)]
    #[bench::alternating(args = (10usize), setup = setup_native_42891fbb3239396d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42891fbb3239396d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42891fbb3239396d)]
    fn native_42891fbb3239396d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42891fbb3239396d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42891fbb3239396d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_42891FBB3239396D, GROUP_NAME, "count_rust_w_d_42891fbb3239396d")]
    #[bench::empty(args = (0usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42891fbb3239396d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42891fbb3239396d)]
    fn rust_42891fbb3239396d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42891fbb3239396d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42891fbb3239396d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42891FBB3239396D,
        GROUP_NAME,
        "count_rust_w_d_42891fbb3239396d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42891fbb3239396d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42891fbb3239396d)]
    fn reference_42891fbb3239396d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42891fbb3239396d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc00d740bf78145e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC00D740BF78145E,
        GROUP_NAME,
        "count_python_w_w_cc00d740bf78145e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc00d740bf78145e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc00d740bf78145e)]
    fn native_cc00d740bf78145e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc00d740bf78145e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc00d740bf78145e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CC00D740BF78145E, GROUP_NAME, "count_rust_w_w_cc00d740bf78145e")]
    #[bench::empty(args = (0usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc00d740bf78145e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc00d740bf78145e)]
    fn rust_cc00d740bf78145e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc00d740bf78145e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc00d740bf78145e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC00D740BF78145E,
        GROUP_NAME,
        "count_rust_w_w_cc00d740bf78145e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc00d740bf78145e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc00d740bf78145e)]
    fn reference_cc00d740bf78145e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc00d740bf78145e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba2b3fa2f010b681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA2B3FA2F010B681,
        GROUP_NAME,
        "count_python_p_title_p_series_ba2b3fa2f010b681"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba2b3fa2f010b681)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba2b3fa2f010b681)]
    fn native_ba2b3fa2f010b681(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba2b3fa2f010b681"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba2b3fa2f010b681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA2B3FA2F010B681,
        GROUP_NAME,
        "count_rust_p_title_p_series_ba2b3fa2f010b681"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba2b3fa2f010b681)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba2b3fa2f010b681)]
    fn rust_ba2b3fa2f010b681(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba2b3fa2f010b681"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba2b3fa2f010b681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA2B3FA2F010B681,
        GROUP_NAME,
        "count_rust_p_title_p_series_ba2b3fa2f010b681"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba2b3fa2f010b681)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba2b3fa2f010b681)]
    fn reference_ba2b3fa2f010b681(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba2b3fa2f010b681"
        );
        std::hint::black_box(result)
    }
    fn setup_native_234a6870eb4ee86e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_234A6870EB4EE86E,
        GROUP_NAME,
        "count_python_a_z_a_z_234a6870eb4ee86e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::space_run(args = (8usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::alternating(args = (10usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_234a6870eb4ee86e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_234a6870eb4ee86e)]
    fn native_234a6870eb4ee86e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_234a6870eb4ee86e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_234a6870eb4ee86e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_234A6870EB4EE86E,
        GROUP_NAME,
        "count_rust_a_z_a_z_234a6870eb4ee86e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_234a6870eb4ee86e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_234a6870eb4ee86e)]
    fn rust_234a6870eb4ee86e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_234a6870eb4ee86e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_234a6870eb4ee86e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_234A6870EB4EE86E,
        GROUP_NAME,
        "count_rust_a_z_a_z_234a6870eb4ee86e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_234a6870eb4ee86e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_234a6870eb4ee86e)]
    fn reference_234a6870eb4ee86e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_234a6870eb4ee86e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da35d0ac7badd46f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA35D0AC7BADD46F,
        GROUP_NAME,
        "count_python_pattern_da35d0ac7badd46f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::space_run(args = (8usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::alternating(args = (10usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da35d0ac7badd46f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da35d0ac7badd46f)]
    fn native_da35d0ac7badd46f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da35d0ac7badd46f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da35d0ac7badd46f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA35D0AC7BADD46F,
        GROUP_NAME,
        "count_rust_pattern_da35d0ac7badd46f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da35d0ac7badd46f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da35d0ac7badd46f)]
    fn rust_da35d0ac7badd46f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da35d0ac7badd46f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da35d0ac7badd46f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA35D0AC7BADD46F,
        GROUP_NAME,
        "count_rust_pattern_da35d0ac7badd46f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da35d0ac7badd46f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da35d0ac7badd46f)]
    fn reference_da35d0ac7badd46f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da35d0ac7badd46f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4701b304d45edece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4701B304D45EDECE,
        GROUP_NAME,
        "count_python_a_za_z_a_4701b304d45edece"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4701b304d45edece)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4701b304d45edece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4701b304d45edece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4701b304d45edece)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4701b304d45edece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4701b304d45edece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4701b304d45edece)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4701b304d45edece)]
    #[bench::space_run(args = (8usize), setup = setup_native_4701b304d45edece)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4701b304d45edece)]
    #[bench::alternating(args = (10usize), setup = setup_native_4701b304d45edece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4701b304d45edece)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4701b304d45edece)]
    fn native_4701b304d45edece(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4701b304d45edece"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4701b304d45edece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4701B304D45EDECE,
        GROUP_NAME,
        "count_rust_a_za_z_a_4701b304d45edece"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4701b304d45edece)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4701b304d45edece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4701b304d45edece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4701b304d45edece)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4701b304d45edece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4701b304d45edece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4701b304d45edece)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4701b304d45edece)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4701b304d45edece)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4701b304d45edece)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4701b304d45edece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4701b304d45edece)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4701b304d45edece)]
    fn rust_4701b304d45edece(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4701b304d45edece"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4701b304d45edece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4701B304D45EDECE,
        GROUP_NAME,
        "count_rust_a_za_z_a_4701b304d45edece"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4701b304d45edece)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4701b304d45edece)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4701b304d45edece)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4701b304d45edece)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4701b304d45edece)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4701b304d45edece)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4701b304d45edece)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4701b304d45edece)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4701b304d45edece)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4701b304d45edece)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4701b304d45edece)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4701b304d45edece)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4701b304d45edece)]
    fn reference_4701b304d45edece(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4701b304d45edece"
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
                criterion::BenchmarkId::new(NATIVE_0E55F3357F5B55BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e55f3357f5b55be(regime);
                    bencher.iter(|| native_0e55f3357f5b55be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E55F3357F5B55BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e55f3357f5b55be(regime);
                    bencher.iter(|| rust_0e55f3357f5b55be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E55F3357F5B55BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e55f3357f5b55be(regime);
                    bencher.iter(|| reference_0e55f3357f5b55be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CD87C40D1FDCF20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cd87c40d1fdcf20(regime);
                    bencher.iter(|| native_8cd87c40d1fdcf20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CD87C40D1FDCF20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cd87c40d1fdcf20(regime);
                    bencher.iter(|| rust_8cd87c40d1fdcf20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CD87C40D1FDCF20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cd87c40d1fdcf20(regime);
                    bencher.iter(|| reference_8cd87c40d1fdcf20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3917242A2707C6BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3917242a2707c6bf(regime);
                    bencher.iter(|| native_3917242a2707c6bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3917242A2707C6BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3917242a2707c6bf(regime);
                    bencher.iter(|| rust_3917242a2707c6bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3917242A2707C6BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3917242a2707c6bf(regime);
                    bencher.iter(|| reference_3917242a2707c6bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_743DAE0776A3866E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_743dae0776a3866e(regime);
                    bencher.iter(|| native_743dae0776a3866e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_743DAE0776A3866E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_743dae0776a3866e(regime);
                    bencher.iter(|| rust_743dae0776a3866e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_743DAE0776A3866E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_743dae0776a3866e(regime);
                    bencher.iter(|| reference_743dae0776a3866e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EC5EFECA98393E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ec5efeca98393e2(regime);
                    bencher.iter(|| native_8ec5efeca98393e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EC5EFECA98393E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ec5efeca98393e2(regime);
                    bencher.iter(|| rust_8ec5efeca98393e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EC5EFECA98393E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ec5efeca98393e2(regime);
                    bencher.iter(|| reference_8ec5efeca98393e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4A8073F9A031B7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4a8073f9a031b7f(regime);
                    bencher.iter(|| native_e4a8073f9a031b7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4A8073F9A031B7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4a8073f9a031b7f(regime);
                    bencher.iter(|| rust_e4a8073f9a031b7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4A8073F9A031B7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4a8073f9a031b7f(regime);
                    bencher.iter(|| reference_e4a8073f9a031b7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97C7B691CCCCB645.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97c7b691ccccb645(regime);
                    bencher.iter(|| native_97c7b691ccccb645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97C7B691CCCCB645.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97c7b691ccccb645(regime);
                    bencher.iter(|| rust_97c7b691ccccb645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97C7B691CCCCB645.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97c7b691ccccb645(regime);
                    bencher.iter(|| reference_97c7b691ccccb645(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B0F154819775633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b0f154819775633(regime);
                    bencher.iter(|| native_4b0f154819775633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B0F154819775633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b0f154819775633(regime);
                    bencher.iter(|| rust_4b0f154819775633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B0F154819775633.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b0f154819775633(regime);
                    bencher.iter(|| reference_4b0f154819775633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56E0B7BCCDC8149F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56e0b7bccdc8149f(regime);
                    bencher.iter(|| native_56e0b7bccdc8149f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56E0B7BCCDC8149F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56e0b7bccdc8149f(regime);
                    bencher.iter(|| rust_56e0b7bccdc8149f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56E0B7BCCDC8149F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56e0b7bccdc8149f(regime);
                    bencher.iter(|| reference_56e0b7bccdc8149f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE033862E0038E93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae033862e0038e93(regime);
                    bencher.iter(|| native_ae033862e0038e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE033862E0038E93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae033862e0038e93(regime);
                    bencher.iter(|| rust_ae033862e0038e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE033862E0038E93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae033862e0038e93(regime);
                    bencher.iter(|| reference_ae033862e0038e93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2AE75859CDFAAD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2ae75859cdfaad2(regime);
                    bencher.iter(|| native_c2ae75859cdfaad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2AE75859CDFAAD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2ae75859cdfaad2(regime);
                    bencher.iter(|| rust_c2ae75859cdfaad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2AE75859CDFAAD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2ae75859cdfaad2(regime);
                    bencher.iter(|| reference_c2ae75859cdfaad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F47C55F34A682B7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f47c55f34a682b7b(regime);
                    bencher.iter(|| native_f47c55f34a682b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F47C55F34A682B7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f47c55f34a682b7b(regime);
                    bencher.iter(|| rust_f47c55f34a682b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F47C55F34A682B7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f47c55f34a682b7b(regime);
                    bencher.iter(|| reference_f47c55f34a682b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3EA64861C5D6854E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ea64861c5d6854e(regime);
                    bencher.iter(|| native_3ea64861c5d6854e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EA64861C5D6854E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ea64861c5d6854e(regime);
                    bencher.iter(|| rust_3ea64861c5d6854e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EA64861C5D6854E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ea64861c5d6854e(regime);
                    bencher.iter(|| reference_3ea64861c5d6854e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A0BDB5CD49BB5FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a0bdb5cd49bb5fb(regime);
                    bencher.iter(|| native_0a0bdb5cd49bb5fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A0BDB5CD49BB5FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a0bdb5cd49bb5fb(regime);
                    bencher.iter(|| rust_0a0bdb5cd49bb5fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A0BDB5CD49BB5FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a0bdb5cd49bb5fb(regime);
                    bencher.iter(|| reference_0a0bdb5cd49bb5fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14906E0684C884B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14906e0684c884b2(regime);
                    bencher.iter(|| native_14906e0684c884b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14906E0684C884B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14906e0684c884b2(regime);
                    bencher.iter(|| rust_14906e0684c884b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14906E0684C884B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14906e0684c884b2(regime);
                    bencher.iter(|| reference_14906e0684c884b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D2D13F57FD3912D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d2d13f57fd3912d(regime);
                    bencher.iter(|| native_0d2d13f57fd3912d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D2D13F57FD3912D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d2d13f57fd3912d(regime);
                    bencher.iter(|| rust_0d2d13f57fd3912d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D2D13F57FD3912D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d2d13f57fd3912d(regime);
                    bencher.iter(|| reference_0d2d13f57fd3912d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65A4C430D1EAF455.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65a4c430d1eaf455(regime);
                    bencher.iter(|| native_65a4c430d1eaf455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65A4C430D1EAF455.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65a4c430d1eaf455(regime);
                    bencher.iter(|| rust_65a4c430d1eaf455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65A4C430D1EAF455.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65a4c430d1eaf455(regime);
                    bencher.iter(|| reference_65a4c430d1eaf455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_830EAB3953B5D8C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_830eab3953b5d8c4(regime);
                    bencher.iter(|| native_830eab3953b5d8c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_830EAB3953B5D8C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_830eab3953b5d8c4(regime);
                    bencher.iter(|| rust_830eab3953b5d8c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_830EAB3953B5D8C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_830eab3953b5d8c4(regime);
                    bencher.iter(|| reference_830eab3953b5d8c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B182DE1572B3A213.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b182de1572b3a213(regime);
                    bencher.iter(|| native_b182de1572b3a213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B182DE1572B3A213.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b182de1572b3a213(regime);
                    bencher.iter(|| rust_b182de1572b3a213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B182DE1572B3A213.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b182de1572b3a213(regime);
                    bencher.iter(|| reference_b182de1572b3a213(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63D3F6890783AA09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63d3f6890783aa09(regime);
                    bencher.iter(|| native_63d3f6890783aa09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63D3F6890783AA09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63d3f6890783aa09(regime);
                    bencher.iter(|| rust_63d3f6890783aa09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63D3F6890783AA09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63d3f6890783aa09(regime);
                    bencher.iter(|| reference_63d3f6890783aa09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA26745B1BB98057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca26745b1bb98057(regime);
                    bencher.iter(|| native_ca26745b1bb98057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA26745B1BB98057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca26745b1bb98057(regime);
                    bencher.iter(|| rust_ca26745b1bb98057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA26745B1BB98057.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca26745b1bb98057(regime);
                    bencher.iter(|| reference_ca26745b1bb98057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49F2D25BEE8DBD37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49f2d25bee8dbd37(regime);
                    bencher.iter(|| native_49f2d25bee8dbd37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49F2D25BEE8DBD37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49f2d25bee8dbd37(regime);
                    bencher.iter(|| rust_49f2d25bee8dbd37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49F2D25BEE8DBD37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49f2d25bee8dbd37(regime);
                    bencher.iter(|| reference_49f2d25bee8dbd37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFFFE443263CAA1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efffe443263caa1d(regime);
                    bencher.iter(|| native_efffe443263caa1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFFFE443263CAA1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efffe443263caa1d(regime);
                    bencher.iter(|| rust_efffe443263caa1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFFFE443263CAA1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efffe443263caa1d(regime);
                    bencher.iter(|| reference_efffe443263caa1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D0638FE04BEB97B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d0638fe04beb97b(regime);
                    bencher.iter(|| native_6d0638fe04beb97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D0638FE04BEB97B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d0638fe04beb97b(regime);
                    bencher.iter(|| rust_6d0638fe04beb97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D0638FE04BEB97B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d0638fe04beb97b(regime);
                    bencher.iter(|| reference_6d0638fe04beb97b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF8DA3E0086B28F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af8da3e0086b28f3(regime);
                    bencher.iter(|| native_af8da3e0086b28f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF8DA3E0086B28F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af8da3e0086b28f3(regime);
                    bencher.iter(|| rust_af8da3e0086b28f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF8DA3E0086B28F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af8da3e0086b28f3(regime);
                    bencher.iter(|| reference_af8da3e0086b28f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08FFE2A22EA9E13F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08ffe2a22ea9e13f(regime);
                    bencher.iter(|| native_08ffe2a22ea9e13f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08FFE2A22EA9E13F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08ffe2a22ea9e13f(regime);
                    bencher.iter(|| rust_08ffe2a22ea9e13f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08FFE2A22EA9E13F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08ffe2a22ea9e13f(regime);
                    bencher.iter(|| reference_08ffe2a22ea9e13f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42891FBB3239396D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42891fbb3239396d(regime);
                    bencher.iter(|| native_42891fbb3239396d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42891FBB3239396D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42891fbb3239396d(regime);
                    bencher.iter(|| rust_42891fbb3239396d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42891FBB3239396D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42891fbb3239396d(regime);
                    bencher.iter(|| reference_42891fbb3239396d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC00D740BF78145E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc00d740bf78145e(regime);
                    bencher.iter(|| native_cc00d740bf78145e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC00D740BF78145E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc00d740bf78145e(regime);
                    bencher.iter(|| rust_cc00d740bf78145e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC00D740BF78145E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc00d740bf78145e(regime);
                    bencher.iter(|| reference_cc00d740bf78145e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA2B3FA2F010B681.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba2b3fa2f010b681(regime);
                    bencher.iter(|| native_ba2b3fa2f010b681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA2B3FA2F010B681.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba2b3fa2f010b681(regime);
                    bencher.iter(|| rust_ba2b3fa2f010b681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA2B3FA2F010B681.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba2b3fa2f010b681(regime);
                    bencher.iter(|| reference_ba2b3fa2f010b681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_234A6870EB4EE86E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_234a6870eb4ee86e(regime);
                    bencher.iter(|| native_234a6870eb4ee86e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_234A6870EB4EE86E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_234a6870eb4ee86e(regime);
                    bencher.iter(|| rust_234a6870eb4ee86e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_234A6870EB4EE86E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_234a6870eb4ee86e(regime);
                    bencher.iter(|| reference_234a6870eb4ee86e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA35D0AC7BADD46F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da35d0ac7badd46f(regime);
                    bencher.iter(|| native_da35d0ac7badd46f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA35D0AC7BADD46F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da35d0ac7badd46f(regime);
                    bencher.iter(|| rust_da35d0ac7badd46f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA35D0AC7BADD46F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da35d0ac7badd46f(regime);
                    bencher.iter(|| reference_da35d0ac7badd46f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4701B304D45EDECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4701b304d45edece(regime);
                    bencher.iter(|| native_4701b304d45edece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4701B304D45EDECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4701b304d45edece(regime);
                    bencher.iter(|| rust_4701b304d45edece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4701B304D45EDECE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4701b304d45edece(regime);
                    bencher.iter(|| reference_4701b304d45edece(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0E55F3357F5B55BE , RUST_0E55F3357F5B55BE , REFERENCE_0E55F3357F5B55BE , NATIVE_8CD87C40D1FDCF20 , RUST_8CD87C40D1FDCF20 , REFERENCE_8CD87C40D1FDCF20 , NATIVE_3917242A2707C6BF , RUST_3917242A2707C6BF , REFERENCE_3917242A2707C6BF , NATIVE_743DAE0776A3866E , RUST_743DAE0776A3866E , REFERENCE_743DAE0776A3866E , NATIVE_8EC5EFECA98393E2 , RUST_8EC5EFECA98393E2 , REFERENCE_8EC5EFECA98393E2 , NATIVE_E4A8073F9A031B7F , RUST_E4A8073F9A031B7F , REFERENCE_E4A8073F9A031B7F , NATIVE_97C7B691CCCCB645 , RUST_97C7B691CCCCB645 , REFERENCE_97C7B691CCCCB645 , NATIVE_4B0F154819775633 , RUST_4B0F154819775633 , REFERENCE_4B0F154819775633 , NATIVE_56E0B7BCCDC8149F , RUST_56E0B7BCCDC8149F , REFERENCE_56E0B7BCCDC8149F , NATIVE_AE033862E0038E93 , RUST_AE033862E0038E93 , REFERENCE_AE033862E0038E93 , NATIVE_C2AE75859CDFAAD2 , RUST_C2AE75859CDFAAD2 , REFERENCE_C2AE75859CDFAAD2 , NATIVE_F47C55F34A682B7B , RUST_F47C55F34A682B7B , REFERENCE_F47C55F34A682B7B , NATIVE_3EA64861C5D6854E , RUST_3EA64861C5D6854E , REFERENCE_3EA64861C5D6854E , NATIVE_0A0BDB5CD49BB5FB , RUST_0A0BDB5CD49BB5FB , REFERENCE_0A0BDB5CD49BB5FB , NATIVE_14906E0684C884B2 , RUST_14906E0684C884B2 , REFERENCE_14906E0684C884B2 , NATIVE_0D2D13F57FD3912D , RUST_0D2D13F57FD3912D , REFERENCE_0D2D13F57FD3912D , NATIVE_65A4C430D1EAF455 , RUST_65A4C430D1EAF455 , REFERENCE_65A4C430D1EAF455 , NATIVE_830EAB3953B5D8C4 , RUST_830EAB3953B5D8C4 , REFERENCE_830EAB3953B5D8C4 , NATIVE_B182DE1572B3A213 , RUST_B182DE1572B3A213 , REFERENCE_B182DE1572B3A213 , NATIVE_63D3F6890783AA09 , RUST_63D3F6890783AA09 , REFERENCE_63D3F6890783AA09 , NATIVE_CA26745B1BB98057 , RUST_CA26745B1BB98057 , REFERENCE_CA26745B1BB98057 , NATIVE_49F2D25BEE8DBD37 , RUST_49F2D25BEE8DBD37 , REFERENCE_49F2D25BEE8DBD37 , NATIVE_EFFFE443263CAA1D , RUST_EFFFE443263CAA1D , REFERENCE_EFFFE443263CAA1D , NATIVE_6D0638FE04BEB97B , RUST_6D0638FE04BEB97B , REFERENCE_6D0638FE04BEB97B , NATIVE_AF8DA3E0086B28F3 , RUST_AF8DA3E0086B28F3 , REFERENCE_AF8DA3E0086B28F3 , NATIVE_08FFE2A22EA9E13F , RUST_08FFE2A22EA9E13F , REFERENCE_08FFE2A22EA9E13F , NATIVE_42891FBB3239396D , RUST_42891FBB3239396D , REFERENCE_42891FBB3239396D , NATIVE_CC00D740BF78145E , RUST_CC00D740BF78145E , REFERENCE_CC00D740BF78145E , NATIVE_BA2B3FA2F010B681 , RUST_BA2B3FA2F010B681 , REFERENCE_BA2B3FA2F010B681 , NATIVE_234A6870EB4EE86E , RUST_234A6870EB4EE86E , REFERENCE_234A6870EB4EE86E , NATIVE_DA35D0AC7BADD46F , RUST_DA35D0AC7BADD46F , REFERENCE_DA35D0AC7BADD46F , NATIVE_4701B304D45EDECE , RUST_4701B304D45EDECE , REFERENCE_4701B304D45EDECE] , } , } ,);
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
