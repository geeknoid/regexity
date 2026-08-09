//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_foreign_syntax_002";
regexity::regex!(Native0, "\\s+{(\\d+), labels},$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(\\s+)({(?:open|print|exec)?sql})",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(\\s+)({(?:opensql|execsql|printsql|sql|stop)})?>>>\\s?(.+)",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^(\\s+){stop}", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(From |[\\041-\\071\\073-\\176]*:|[\\t ])",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^[\\t \\x21-\\x7e]*\\Z", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^[\\w._]+\\Z", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^[^:\\s][^:\\r\\n]*\\Z", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^\\S[^\\r\\n]*\\Z|^\\Z", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "^{(.*)}$", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "static label labels\\[(\\d+)\\] = {$",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "static dfa dfas\\[(\\d+)\\] = {$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "static state states_(\\d+)\\[(\\d+)\\] = {$",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "static arc arcs_(\\d+)_(\\d+)\\[(\\d+)\\] = {$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "yt\\.setConfig\\(\\s*(?P<json>{\\s*(?s:.+?)\\s*})\\s*\\);",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "CBC\\.APP\\.Caffeine\\.initInstance\\(({.+?})\\);",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "{([^}]*)}(.*)", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "{[^}]*}", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
static ENTRIES: [support::Entry; 18usize] = [
    support::Entry {
        local: 0usize,
        index: 8333usize,
        id: "357c1e5b07200e7c",
        pattern: "\\s+{(\\d+), labels},$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L229",
        dialect: "python",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\s+{(\\d+), labels},$\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 10064usize,
        id: "20b526ac5b832e2e",
        pattern: "^(\\s+)({(?:open|print|exec)?sql})",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L139",
        dialect: "python",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(\\s+)({(?:open|print|exec)?sql})\n           ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 10063usize,
        id: "24a45f69acfa6f44",
        pattern: "^(\\s+)({(?:opensql|execsql|printsql|sql|stop)})?>>>\\s?(.+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L134",
        dialect: "python",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(\\s+)({(?:opensql|execsql|printsql|sql|stop)})?>>>\\s?(.+)\n           ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 10066usize,
        id: "a0e648b036cb55d6",
        pattern: "^(\\s+){stop}",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L140",
        dialect: "python",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(\\s+){stop}\n           ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9556usize,
        id: "531ac4d1fc167cb9",
        pattern: "^(From |[\\041-\\071\\073-\\176]*:|[\\t ])",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/feedparser.py#L37",
        dialect: "python",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(From |[\\041-\\071\\073-\\176]*:|[\\t ])\n             ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 11277usize,
        id: "79140ad333683ac7",
        pattern: "^[\\t \\x21-\\x7e]*\\Z",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/utils/http.py#L424",
        dialect: "python",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[\\t \\x21-\\x7e]*\\Z\n                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 11294usize,
        id: "e28ec2557d287f1e",
        pattern: "^[\\w._]+\\Z",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/utils.py#L79",
        dialect: "python",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[\\w._]+\\Z\n            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 11362usize,
        id: "fa75d9017db2a84e",
        pattern: "^[^:\\s][^:\\r\\n]*\\Z",
        engine: "Python re",
        url: "https://github.com/psf/requests/blob/5460f467b02e49471c0fd6cfc9ca0adab6351f98/src/requests/_internal_utils.py#L14",
        dialect: "python",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[^:\\s][^:\\r\\n]*\\Z\n                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 11870usize,
        id: "c8ad2b12a74c6fd8",
        pattern: "^\\S[^\\r\\n]*\\Z|^\\Z",
        engine: "Python re",
        url: "https://github.com/psf/requests/blob/5460f467b02e49471c0fd6cfc9ca0adab6351f98/src/requests/_internal_utils.py#L16",
        dialect: "python",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\S[^\\r\\n]*\\Z|^\\Z\n               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 12962usize,
        id: "07dd1ba3388cf528",
        pattern: "^{(.*)}$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/array.py#L481",
        dialect: "python",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^{(.*)}$\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 13771usize,
        id: "5a6f1157feac41a6",
        pattern: "static label labels\\[(\\d+)\\] = {$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L200",
        dialect: "python",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    static label labels\\[(\\d+)\\] = {$\n                                    ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 13770usize,
        id: "7dc5d73fcb966b12",
        pattern: "static dfa dfas\\[(\\d+)\\] = {$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L168",
        dialect: "python",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    static dfa dfas\\[(\\d+)\\] = {$\n                                ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 13772usize,
        id: "6ed1466671246059",
        pattern: "static state states_(\\d+)\\[(\\d+)\\] = {$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L147",
        dialect: "python",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    static state states_(\\d+)\\[(\\d+)\\] = {$\n                                          ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 13769usize,
        id: "ba0058c89c888c6e",
        pattern: "static arc arcs_(\\d+)_(\\d+)\\[(\\d+)\\] = {$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L133",
        dialect: "python",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    static arc arcs_(\\d+)_(\\d+)\\[(\\d+)\\] = {$\n                                            ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 13931usize,
        id: "3ac3a33bd47947a7",
        pattern: "yt\\.setConfig\\(\\s*(?P<json>{\\s*(?s:.+?)\\s*})\\s*\\);",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/archiveorg.py#L912",
        dialect: "python",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    yt\\.setConfig\\(\\s*(?P<json>{\\s*(?s:.+?)\\s*})\\s*\\);\n                               ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 4673usize,
        id: "65179cf64e233663",
        pattern: "CBC\\.APP\\.Caffeine\\.initInstance\\(({.+?})\\);",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/cbc.py#L148",
        dialect: "python",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    CBC\\.APP\\.Caffeine\\.initInstance\\(({.+?})\\);\n                                       ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 15533usize,
        id: "a8cfb61d4f32849c",
        pattern: "{([^}]*)}(.*)",
        engine: "Python re",
        url: "https://github.com/Shadowknight9284/NNAT/blob/27e35049b714882cf3f80aa1b805a2cc8c7274df/my_venv/Lib/site-packages/html5lib/treewalkers/etree.py#L11",
        dialect: "python",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {([^}]*)}(.*)\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 15382usize,
        id: "a91c56b9940dec7c",
        pattern: "{[^}]*}",
        engine: "Python re",
        url: "https://github.com/khaledd20/EFFD/blob/c29f1931954fe704ae4274b1fb7dd8c632e60e6b/functions/venv/Lib/site-packages/googleapiclient/discovery.py#L84",
        dialect: "python",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {[^}]*}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_357c1e5b07200e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_357C1E5B07200E7C,
        GROUP_NAME,
        "count_python_s_d_labels_357c1e5b07200e7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_357c1e5b07200e7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_357c1e5b07200e7c)]
    fn native_357c1e5b07200e7c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_357c1e5b07200e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20b526ac5b832e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20B526AC5B832E2E,
        GROUP_NAME,
        "count_python_s_open_print_exec_20b526ac5b832e2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20b526ac5b832e2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20b526ac5b832e2e)]
    fn native_20b526ac5b832e2e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20b526ac5b832e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24a45f69acfa6f44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24A45F69ACFA6F44,
        GROUP_NAME,
        "count_python_s_opensql_execsql_printsql_24a45f69acfa6f44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::space_run(args = (8usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::alternating(args = (10usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24a45f69acfa6f44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24a45f69acfa6f44)]
    fn native_24a45f69acfa6f44(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24a45f69acfa6f44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0e648b036cb55d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0E648B036CB55D6,
        GROUP_NAME,
        "count_python_s_stop_a0e648b036cb55d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0e648b036cb55d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0e648b036cb55d6)]
    fn native_a0e648b036cb55d6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0e648b036cb55d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_531ac4d1fc167cb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_531AC4D1FC167CB9,
        GROUP_NAME,
        "count_python_from_041_071_073_531ac4d1fc167cb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_531ac4d1fc167cb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_531ac4d1fc167cb9)]
    fn native_531ac4d1fc167cb9(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_531ac4d1fc167cb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79140ad333683ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79140AD333683AC7,
        GROUP_NAME,
        "count_python_t_x21_x7e_z_79140ad333683ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79140ad333683ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79140ad333683ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79140ad333683ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79140ad333683ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79140ad333683ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79140ad333683ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79140ad333683ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79140ad333683ac7)]
    #[bench::space_run(args = (8usize), setup = setup_native_79140ad333683ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79140ad333683ac7)]
    #[bench::alternating(args = (10usize), setup = setup_native_79140ad333683ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79140ad333683ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79140ad333683ac7)]
    fn native_79140ad333683ac7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79140ad333683ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e28ec2557d287f1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E28EC2557D287F1E,
        GROUP_NAME,
        "count_python_w_z_e28ec2557d287f1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e28ec2557d287f1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e28ec2557d287f1e)]
    fn native_e28ec2557d287f1e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e28ec2557d287f1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa75d9017db2a84e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA75D9017DB2A84E,
        GROUP_NAME,
        "count_python_s_r_n_z_fa75d9017db2a84e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa75d9017db2a84e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa75d9017db2a84e)]
    fn native_fa75d9017db2a84e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa75d9017db2a84e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8ad2b12a74c6fd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8AD2B12A74C6FD8,
        GROUP_NAME,
        "count_python_s_r_n_z_c8ad2b12a74c6fd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8ad2b12a74c6fd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8ad2b12a74c6fd8)]
    fn native_c8ad2b12a74c6fd8(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8ad2b12a74c6fd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07dd1ba3388cf528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07DD1BA3388CF528,
        GROUP_NAME,
        "count_python_pattern_07dd1ba3388cf528"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::space_run(args = (8usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::alternating(args = (10usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07dd1ba3388cf528)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07dd1ba3388cf528)]
    fn native_07dd1ba3388cf528(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07dd1ba3388cf528"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a6f1157feac41a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A6F1157FEAC41A6,
        GROUP_NAME,
        "count_python_static_label_labels_d_5a6f1157feac41a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a6f1157feac41a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a6f1157feac41a6)]
    fn native_5a6f1157feac41a6(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a6f1157feac41a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7dc5d73fcb966b12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DC5D73FCB966B12,
        GROUP_NAME,
        "count_python_static_dfa_dfas_d_7dc5d73fcb966b12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::space_run(args = (8usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::alternating(args = (10usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7dc5d73fcb966b12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7dc5d73fcb966b12)]
    fn native_7dc5d73fcb966b12(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7dc5d73fcb966b12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ed1466671246059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6ED1466671246059,
        GROUP_NAME,
        "count_python_static_state_states_d_6ed1466671246059"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ed1466671246059)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ed1466671246059)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ed1466671246059)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ed1466671246059)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ed1466671246059)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ed1466671246059)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ed1466671246059)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ed1466671246059)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ed1466671246059)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ed1466671246059)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ed1466671246059)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ed1466671246059)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ed1466671246059)]
    fn native_6ed1466671246059(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ed1466671246059"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba0058c89c888c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA0058C89C888C6E,
        GROUP_NAME,
        "count_python_static_arc_arcs_d_ba0058c89c888c6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba0058c89c888c6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba0058c89c888c6e)]
    fn native_ba0058c89c888c6e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba0058c89c888c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ac3a33bd47947a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AC3A33BD47947A7,
        GROUP_NAME,
        "count_python_yt_setconfig_s_p_3ac3a33bd47947a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ac3a33bd47947a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ac3a33bd47947a7)]
    fn native_3ac3a33bd47947a7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ac3a33bd47947a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65179cf64e233663(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65179CF64E233663,
        GROUP_NAME,
        "count_python_cbc_app_caffeine_initinstanc_65179cf64e233663"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65179cf64e233663)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65179cf64e233663)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65179cf64e233663)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65179cf64e233663)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65179cf64e233663)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65179cf64e233663)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65179cf64e233663)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65179cf64e233663)]
    #[bench::space_run(args = (8usize), setup = setup_native_65179cf64e233663)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65179cf64e233663)]
    #[bench::alternating(args = (10usize), setup = setup_native_65179cf64e233663)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65179cf64e233663)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65179cf64e233663)]
    fn native_65179cf64e233663(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65179cf64e233663"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8cfb61d4f32849c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8CFB61D4F32849C,
        GROUP_NAME,
        "count_python_pattern_a8cfb61d4f32849c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8cfb61d4f32849c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8cfb61d4f32849c)]
    fn native_a8cfb61d4f32849c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8cfb61d4f32849c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a91c56b9940dec7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A91C56B9940DEC7C,
        GROUP_NAME,
        "count_python_pattern_a91c56b9940dec7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a91c56b9940dec7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a91c56b9940dec7c)]
    fn native_a91c56b9940dec7c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a91c56b9940dec7c"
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
                criterion::BenchmarkId::new(NATIVE_357C1E5B07200E7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_357c1e5b07200e7c(regime);
                    bencher.iter(|| native_357c1e5b07200e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20B526AC5B832E2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20b526ac5b832e2e(regime);
                    bencher.iter(|| native_20b526ac5b832e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24A45F69ACFA6F44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24a45f69acfa6f44(regime);
                    bencher.iter(|| native_24a45f69acfa6f44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0E648B036CB55D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0e648b036cb55d6(regime);
                    bencher.iter(|| native_a0e648b036cb55d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_531AC4D1FC167CB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_531ac4d1fc167cb9(regime);
                    bencher.iter(|| native_531ac4d1fc167cb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79140AD333683AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79140ad333683ac7(regime);
                    bencher.iter(|| native_79140ad333683ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E28EC2557D287F1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e28ec2557d287f1e(regime);
                    bencher.iter(|| native_e28ec2557d287f1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA75D9017DB2A84E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa75d9017db2a84e(regime);
                    bencher.iter(|| native_fa75d9017db2a84e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8AD2B12A74C6FD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8ad2b12a74c6fd8(regime);
                    bencher.iter(|| native_c8ad2b12a74c6fd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07DD1BA3388CF528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07dd1ba3388cf528(regime);
                    bencher.iter(|| native_07dd1ba3388cf528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A6F1157FEAC41A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a6f1157feac41a6(regime);
                    bencher.iter(|| native_5a6f1157feac41a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DC5D73FCB966B12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7dc5d73fcb966b12(regime);
                    bencher.iter(|| native_7dc5d73fcb966b12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6ED1466671246059.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ed1466671246059(regime);
                    bencher.iter(|| native_6ed1466671246059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA0058C89C888C6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba0058c89c888c6e(regime);
                    bencher.iter(|| native_ba0058c89c888c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AC3A33BD47947A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ac3a33bd47947a7(regime);
                    bencher.iter(|| native_3ac3a33bd47947a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65179CF64E233663.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65179cf64e233663(regime);
                    bencher.iter(|| native_65179cf64e233663(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8CFB61D4F32849C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8cfb61d4f32849c(regime);
                    bencher.iter(|| native_a8cfb61d4f32849c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A91C56B9940DEC7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a91c56b9940dec7c(regime);
                    bencher.iter(|| native_a91c56b9940dec7c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_357C1E5B07200E7C , NATIVE_20B526AC5B832E2E , NATIVE_24A45F69ACFA6F44 , NATIVE_A0E648B036CB55D6 , NATIVE_531AC4D1FC167CB9 , NATIVE_79140AD333683AC7 , NATIVE_E28EC2557D287F1E , NATIVE_FA75D9017DB2A84E , NATIVE_C8AD2B12A74C6FD8 , NATIVE_07DD1BA3388CF528 , NATIVE_5A6F1157FEAC41A6 , NATIVE_7DC5D73FCB966B12 , NATIVE_6ED1466671246059 , NATIVE_BA0058C89C888C6E , NATIVE_3AC3A33BD47947A7 , NATIVE_65179CF64E233663 , NATIVE_A8CFB61D4F32849C , NATIVE_A91C56B9940DEC7C] , } , } ,);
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
