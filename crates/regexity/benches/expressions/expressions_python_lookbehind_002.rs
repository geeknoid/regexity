//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_lookbehind_002";
regexity::regex!(
    Native0,
    ".*(.+(?<!\\s)\\.(?:[a-zA-Z_]\\w*)?)$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "<a\\b(?=[^>]* class=\"[^\"]*(?<=[\" ])task-menu-nav-item-link-VIDEO[\" ])(?=[^>]* href=\"([^\"]*))",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "<a\\b(?=[^>]* class=\"[^\"]*(?<=[\" ])courseSectionList-section[\" ])(?=[^>]* href=\"([^\"]*))",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "[\\'\\\"].*(?<![!:=])={1}(?!=)(?![^\\s:])",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "\\B \\B|(?<=[\\w\\-]) (?=[^\\w\\-])|(?<=[^\\w\\-]) (?=[\\w\\-])",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^((?!-)[A-Z\\d-]{1,63}(?<!-)\\.)*((?!-)[A-Z\\d-]{1,63}(?<!-))$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^(.+?)\\s*(?<!\\x00)<(.*?)>$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^(.+?)\\s*(?<!\\x00)<([^<]*?)>$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^(?!-)[a-zA-Z\\d-]{1,63}(?<!-)$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^(?![0-9]+$)(?!-)[a-zA-Z0-9-]{,63}(?<!-)$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "^(?<!-)-[a-zA-Z]*r[a-zA-Z]*", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^(?P<code>.*?)(?P<comment>(?:(?<= )# .*)|(?:^# .*))?$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^(?P<code>.*?)(?P<comment>(?:(?<= )// .*)|(?:^// .*))?$",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^([^@=: ]+)(?:@|==|(?<![<>~!])=|:| )(.*)$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^_{0,2}(?!T[A-Z])(?:[A-Z]+|(?:[A-Z]+[a-z]+)+T?(?<!Type))(?:_co(?:ntra)?)?$",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
static ENTRIES: [support::Entry; 15usize] = [
    support::Entry {
        local: 0usize,
        index: 3425usize,
        id: "8881630add96870e",
        pattern: ".*(.+(?<!\\s)\\.(?:[a-zA-Z_]\\w*)?)$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2636",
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
            "regex parse error:\n    .*(.+(?<!\\s)\\.(?:[a-zA-Z_]\\w*)?)$\n         ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 4357usize,
        id: "cbad34d471535f61",
        pattern: "<a\\b(?=[^>]* class=\"[^\"]*(?<=[\" ])task-menu-nav-item-link-VIDEO[\" ])(?=[^>]* href=\"([^\"]*))",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/alura.py#L138",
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
            "regex parse error:\n    <a\\b(?=[^>]* class=\"[^\"]*(?<=[\" ])task-menu-nav-item-link-VIDEO[\" ])(?=[^>]* href=\"([^\"]*))\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 4356usize,
        id: "9a5358374e56f575",
        pattern: "<a\\b(?=[^>]* class=\"[^\"]*(?<=[\" ])courseSectionList-section[\" ])(?=[^>]* href=\"([^\"]*))",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/alura.py#L135",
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
            "regex parse error:\n    <a\\b(?=[^>]* class=\"[^\"]*(?<=[\" ])courseSectionList-section[\" ])(?=[^>]* href=\"([^\"]*))\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 5618usize,
        id: "67a78e7a75e2b017",
        pattern: "[\\'\\\"].*(?<![!:=])={1}(?!=)(?![^\\s:])",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/black/trans.py#L663",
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
            "regex parse error:\n    [\\'\\\"].*(?<![!:=])={1}(?!=)(?![^\\s:])\n            ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 7269usize,
        id: "88f6ae4a133771e1",
        pattern: "\\B \\B|(?<=[\\w\\-]) (?=[^\\w\\-])|(?<=[^\\w\\-]) (?=[\\w\\-])",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/downloader/mhtml.py#L50",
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
            "regex parse error:\n    \\B \\B|(?<=[\\w\\-]) (?=[^\\w\\-])|(?<=[^\\w\\-]) (?=[\\w\\-])\n          ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 8763usize,
        id: "840d23bb35995c39",
        pattern: "^((?!-)[A-Z\\d-]{1,63}(?<!-)\\.)*((?!-)[A-Z\\d-]{1,63}(?<!-))$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/utils.py#L1321",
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
            "regex parse error:\n    ^((?!-)[A-Z\\d-]{1,63}(?<!-)\\.)*((?!-)[A-Z\\d-]{1,63}(?<!-))$\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 8946usize,
        id: "d081ff8b68c00500",
        pattern: "^(.+?)\\s*(?<!\\x00)<(.*?)>$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/docutils.py#L730",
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
            "regex parse error:\n    ^(.+?)\\s*(?<!\\x00)<(.*?)>$\n             ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 8947usize,
        id: "8d164b92a0d6cfd8",
        pattern: "^(.+?)\\s*(?<!\\x00)<([^<]*?)>$",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/contrib/admindocs/utils.py#L110",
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
            "regex parse error:\n    ^(.+?)\\s*(?<!\\x00)<([^<]*?)>$\n             ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 8992usize,
        id: "8138f8c95c864702",
        pattern: "^(?!-)[a-zA-Z\\d-]{1,63}(?<!-)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/endpoint_provider.py#L46",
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
            "regex parse error:\n    ^(?!-)[a-zA-Z\\d-]{1,63}(?<!-)$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 8995usize,
        id: "c6ec747e1ee4a9e7",
        pattern: "^(?![0-9]+$)(?!-)[a-zA-Z0-9-]{,63}(?<!-)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/utils.py#L1338",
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
            "regex parse error:\n    ^(?![0-9]+$)(?!-)[a-zA-Z0-9-]{,63}(?<!-)$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 9327usize,
        id: "55744d01d669ec26",
        pattern: "^(?<!-)-[a-zA-Z]*r[a-zA-Z]*",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/galaxy.py#L569",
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
            "regex parse error:\n    ^(?<!-)-[a-zA-Z]*r[a-zA-Z]*\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 9478usize,
        id: "69d94dd3f65bd9a6",
        pattern: "^(?P<code>.*?)(?P<comment>(?:(?<= )# .*)|(?:^# .*))?$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L34",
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
            "regex parse error:\n    ^(?P<code>.*?)(?P<comment>(?:(?<= )# .*)|(?:^# .*))?$\n                                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 9479usize,
        id: "baba4389f2c060a2",
        pattern: "^(?P<code>.*?)(?P<comment>(?:(?<= )// .*)|(?:^// .*))?$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L30",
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
            "regex parse error:\n    ^(?P<code>.*?)(?P<comment>(?:(?<= )// .*)|(?:^// .*))?$\n                                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 9800usize,
        id: "eba57b1a3e170908",
        pattern: "^([^@=: ]+)(?:@|==|(?<![<>~!])=|:| )(.*)$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/dependency_specification.py#L190",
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
            "regex parse error:\n    ^([^@=: ]+)(?:@|==|(?<![<>~!])=|:| )(.*)$\n                       ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 15156usize,
        id: "20bb02c2d4c5fa5d",
        pattern: "^_{0,2}(?!T[A-Z])(?:[A-Z]+|(?:[A-Z]+[a-z]+)+T?(?<!Type))(?:_co(?:ntra)?)?$",
        engine: "Python re",
        url: "https://github.com/commitgeist/nlw-expert/blob/15d4762df93c70f5fe39798e986c9fccb8c113b4/Lib/site-packages/pylint/checkers/base/name_checker/checker.py#L41",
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
            "regex parse error:\n    ^_{0,2}(?!T[A-Z])(?:[A-Z]+|(?:[A-Z]+[a-z]+)+T?(?<!Type))(?:_co(?:ntra)?)?$\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_8881630add96870e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8881630ADD96870E,
        GROUP_NAME,
        "count_python_s_a_za_z_8881630add96870e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8881630add96870e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8881630add96870e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8881630add96870e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8881630add96870e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8881630add96870e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8881630add96870e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8881630add96870e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8881630add96870e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8881630add96870e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8881630add96870e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8881630add96870e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8881630add96870e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8881630add96870e)]
    fn native_8881630add96870e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8881630add96870e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbad34d471535f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBAD34D471535F61,
        GROUP_NAME,
        "count_python_a_b_class_task_cbad34d471535f61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbad34d471535f61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbad34d471535f61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbad34d471535f61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbad34d471535f61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbad34d471535f61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbad34d471535f61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbad34d471535f61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbad34d471535f61)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbad34d471535f61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbad34d471535f61)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbad34d471535f61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbad34d471535f61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbad34d471535f61)]
    fn native_cbad34d471535f61(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbad34d471535f61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a5358374e56f575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A5358374E56F575,
        GROUP_NAME,
        "count_python_a_b_class_coursesectionlist_9a5358374e56f575"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a5358374e56f575)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a5358374e56f575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a5358374e56f575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a5358374e56f575)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a5358374e56f575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a5358374e56f575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a5358374e56f575)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a5358374e56f575)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a5358374e56f575)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a5358374e56f575)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a5358374e56f575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a5358374e56f575)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a5358374e56f575)]
    fn native_9a5358374e56f575(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a5358374e56f575"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67a78e7a75e2b017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67A78E7A75E2B017,
        GROUP_NAME,
        "count_python_1_s_67a78e7a75e2b017"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::space_run(args = (8usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::alternating(args = (10usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67a78e7a75e2b017)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67a78e7a75e2b017)]
    fn native_67a78e7a75e2b017(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67a78e7a75e2b017"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88f6ae4a133771e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88F6AE4A133771E1,
        GROUP_NAME,
        "count_python_b_b_w_w_88f6ae4a133771e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88f6ae4a133771e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88f6ae4a133771e1)]
    fn native_88f6ae4a133771e1(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88f6ae4a133771e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_840d23bb35995c39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_840D23BB35995C39,
        GROUP_NAME,
        "count_python_a_z_d_1_840d23bb35995c39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_840d23bb35995c39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_840d23bb35995c39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_840d23bb35995c39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_840d23bb35995c39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_840d23bb35995c39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_840d23bb35995c39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_840d23bb35995c39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_840d23bb35995c39)]
    #[bench::space_run(args = (8usize), setup = setup_native_840d23bb35995c39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_840d23bb35995c39)]
    #[bench::alternating(args = (10usize), setup = setup_native_840d23bb35995c39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_840d23bb35995c39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_840d23bb35995c39)]
    fn native_840d23bb35995c39(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_840d23bb35995c39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d081ff8b68c00500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D081FF8B68C00500,
        GROUP_NAME,
        "count_python_s_x00_d081ff8b68c00500"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::space_run(args = (8usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::alternating(args = (10usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d081ff8b68c00500)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d081ff8b68c00500)]
    fn native_d081ff8b68c00500(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d081ff8b68c00500"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d164b92a0d6cfd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D164B92A0D6CFD8,
        GROUP_NAME,
        "count_python_s_x00_8d164b92a0d6cfd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d164b92a0d6cfd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d164b92a0d6cfd8)]
    fn native_8d164b92a0d6cfd8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d164b92a0d6cfd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8138f8c95c864702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8138F8C95C864702,
        GROUP_NAME,
        "count_python_a_za_z_d_8138f8c95c864702"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8138f8c95c864702)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8138f8c95c864702)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8138f8c95c864702)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8138f8c95c864702)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8138f8c95c864702)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8138f8c95c864702)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8138f8c95c864702)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8138f8c95c864702)]
    #[bench::space_run(args = (8usize), setup = setup_native_8138f8c95c864702)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8138f8c95c864702)]
    #[bench::alternating(args = (10usize), setup = setup_native_8138f8c95c864702)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8138f8c95c864702)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8138f8c95c864702)]
    fn native_8138f8c95c864702(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8138f8c95c864702"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6ec747e1ee4a9e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6EC747E1EE4A9E7,
        GROUP_NAME,
        "count_python_0_9_a_za_c6ec747e1ee4a9e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6ec747e1ee4a9e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6ec747e1ee4a9e7)]
    fn native_c6ec747e1ee4a9e7(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6ec747e1ee4a9e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55744d01d669ec26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55744D01D669EC26,
        GROUP_NAME,
        "count_python_a_za_z_r_55744d01d669ec26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55744d01d669ec26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55744d01d669ec26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55744d01d669ec26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55744d01d669ec26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55744d01d669ec26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55744d01d669ec26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55744d01d669ec26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55744d01d669ec26)]
    #[bench::space_run(args = (8usize), setup = setup_native_55744d01d669ec26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55744d01d669ec26)]
    #[bench::alternating(args = (10usize), setup = setup_native_55744d01d669ec26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55744d01d669ec26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55744d01d669ec26)]
    fn native_55744d01d669ec26(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55744d01d669ec26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69d94dd3f65bd9a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69D94DD3F65BD9A6,
        GROUP_NAME,
        "count_python_p_code_p_comment_69d94dd3f65bd9a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69d94dd3f65bd9a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69d94dd3f65bd9a6)]
    fn native_69d94dd3f65bd9a6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69d94dd3f65bd9a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baba4389f2c060a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BABA4389F2C060A2,
        GROUP_NAME,
        "count_python_p_code_p_comment_baba4389f2c060a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baba4389f2c060a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baba4389f2c060a2)]
    fn native_baba4389f2c060a2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baba4389f2c060a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eba57b1a3e170908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBA57B1A3E170908,
        GROUP_NAME,
        "count_python_pattern_eba57b1a3e170908"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::space_run(args = (8usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::alternating(args = (10usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eba57b1a3e170908)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eba57b1a3e170908)]
    fn native_eba57b1a3e170908(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eba57b1a3e170908"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20bb02c2d4c5fa5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20BB02C2D4C5FA5D,
        GROUP_NAME,
        "count_python_0_2_t_a_20bb02c2d4c5fa5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20bb02c2d4c5fa5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20bb02c2d4c5fa5d)]
    fn native_20bb02c2d4c5fa5d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20bb02c2d4c5fa5d"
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
                criterion::BenchmarkId::new(NATIVE_8881630ADD96870E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8881630add96870e(regime);
                    bencher.iter(|| native_8881630add96870e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBAD34D471535F61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbad34d471535f61(regime);
                    bencher.iter(|| native_cbad34d471535f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A5358374E56F575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a5358374e56f575(regime);
                    bencher.iter(|| native_9a5358374e56f575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67A78E7A75E2B017.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67a78e7a75e2b017(regime);
                    bencher.iter(|| native_67a78e7a75e2b017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88F6AE4A133771E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88f6ae4a133771e1(regime);
                    bencher.iter(|| native_88f6ae4a133771e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_840D23BB35995C39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_840d23bb35995c39(regime);
                    bencher.iter(|| native_840d23bb35995c39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D081FF8B68C00500.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d081ff8b68c00500(regime);
                    bencher.iter(|| native_d081ff8b68c00500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D164B92A0D6CFD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d164b92a0d6cfd8(regime);
                    bencher.iter(|| native_8d164b92a0d6cfd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8138F8C95C864702.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8138f8c95c864702(regime);
                    bencher.iter(|| native_8138f8c95c864702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6EC747E1EE4A9E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6ec747e1ee4a9e7(regime);
                    bencher.iter(|| native_c6ec747e1ee4a9e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55744D01D669EC26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55744d01d669ec26(regime);
                    bencher.iter(|| native_55744d01d669ec26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69D94DD3F65BD9A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69d94dd3f65bd9a6(regime);
                    bencher.iter(|| native_69d94dd3f65bd9a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BABA4389F2C060A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baba4389f2c060a2(regime);
                    bencher.iter(|| native_baba4389f2c060a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBA57B1A3E170908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eba57b1a3e170908(regime);
                    bencher.iter(|| native_eba57b1a3e170908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20BB02C2D4C5FA5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20bb02c2d4c5fa5d(regime);
                    bencher.iter(|| native_20bb02c2d4c5fa5d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8881630ADD96870E , NATIVE_CBAD34D471535F61 , NATIVE_9A5358374E56F575 , NATIVE_67A78E7A75E2B017 , NATIVE_88F6AE4A133771E1 , NATIVE_840D23BB35995C39 , NATIVE_D081FF8B68C00500 , NATIVE_8D164B92A0D6CFD8 , NATIVE_8138F8C95C864702 , NATIVE_C6EC747E1EE4A9E7 , NATIVE_55744D01D669EC26 , NATIVE_69D94DD3F65BD9A6 , NATIVE_BABA4389F2C060A2 , NATIVE_EBA57B1A3E170908 , NATIVE_20BB02C2D4C5FA5D] , } , } ,);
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
