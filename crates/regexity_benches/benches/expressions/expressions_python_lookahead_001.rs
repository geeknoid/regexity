//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_lookahead_001";
regexity::regex!(
    Native0,
    "([A-Z]?[a-z]+)|([A-Z]+(?![a-z]))",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(\\d*\\.?(?=\\d)\\d*)(byte|kb|mb|gb|tb)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(^https?://)(seed\\d+)(?=\\.bitchute\\.com)",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, ":(?![\\\\/])", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "<li data-item-id=[\"\\'][^>]+>\\s*<a href=[\"\\'](?![^\"\\'/]*?/merch)([^\"\\']+)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "[a-zA-Z0-9._:\\-]+(?!=)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\.(?=\\s|$)", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "\\A\n(?:\n   (?P<fill>.)?\n   (?P<align>[<>=^])\n)?\n(?P<sign>[-+ ])?\n(?P<no_neg_0>z)?\n(?P<alt>\\#)?\n(?P<zeropad>0)?\n(?P<minimumwidth>\\d+)?\n(?P<thousands_sep>[,_])?\n(?:\\.\n    (?=[\\d,_])  # lookahead for digit or separator\n    (?P<precision>\\d+)?\n    (?P<frac_separators>[,_])?\n)?\n(?P<type>[eEfFgGn%])?\n\\z\n",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\A[a-zA-Z0-9](?:[a-zA-Z0-9]|-(?=[a-zA-Z0-9])){0,38}\\Z",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "\\]\\((?!\\./)(?!\\.\\./(?:library|concepts)/)(?!https?://)(?!#)([^)\\s]+\\.md)(#[^)]*)?\\)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\]\\((?!https?://)(?!#)([^)\\s#]+\\.md)(#[^)]*)?\\)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\]\\((?!https?:|mailto:|#)([^)]+)\\)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "\\s*(?P<name>\\b[\\w$]+\\b)\\s*(@\\(@\\s*(?P<args>[\\w\\s,]*)\\s*@\\)@|)\\s*((result(\\s*@\\(@\\s*(?P<result>\\b[\\w$]+\\b)\\s*@\\)@|))|(bind\\s*@\\(@\\s*(?P<bind>(?:(?!@\\)@).)*)\\s*@\\)@))*\\s*\\Z",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\s*(@\\(@\\s*(?!/)\\s*(?P<array>.*?)\\s*@\\)@\\s*\\*\\s*(?P<len>.*?)|(\\*\\s*(?P<len2>.*?)|)\\s*(@\\(@\\s*(?!/)\\s*(?P<array2>.*?)\\s*@\\)@|))\\s*(=\\s*(?P<init>.*?)|(@\\(@|)/\\s*(?P<init2>.*?)\\s*/(@\\)@|)|)\\s*\\Z",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\s*:\\s*(?=[^{]+})", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\s*{\\s*(?!};)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "\\x5c(:[\\w\\$]*)(?![:\\w\\$])", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^\n    (\\d\\d?)            # day\n       (?:\\s+|[-\\/])\n    (\\w+)              # month\n        (?:\\s+|[-\\/])\n    (\\d+)              # year\n    (?:\n          (?:\\s+|:)    # separator before clock\n       (\\d\\d?):(\\d\\d)  # hour:min\n       (?::(\\d\\d))?    # optional seconds\n    )?                 # optional clock\n       \\s*\n    (?:\n       ([-+]?\\d{2,4}|(?![APap][Mm]\\b)[A-Za-z]+) # timezone\n       \\s*\n    )?\n    (?:\n       \\(\\w+\\)         # ASCII representation of timezone in parens.\n       \\s*\n    )?$",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^(((?!\\.\\.).+::)|(\\.\\.\\s*sourcecode::(.*py.*)?)|(::))$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^(?!\\*\\* REJECT \\*\\*\\s+DO NOT USE THIS CANDIDATE NUMBER.*)",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:(?P<days>-?\\d+) (days?, )?)?((?:(?P<hours>-?\\d+):)(?=\\d+:\\d+))?(?:(?P<minutes>-?\\d+):)?(?P<seconds>-?\\d+)(?:\\.(?P<microseconds>\\d{1,6})\\d{0,6})?$",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:sqlalchemy\\.(?!testing)|alembic\\.)",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^::ffff:(?=\\d+.\\d+.\\d+.\\d+$)",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^_{0,2}(?!T[A-Z]|Type)[A-Z]+[a-z0-9]+(?:[A-Z][a-z0-9]+)*$",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^P(?!$)(\\d+Y)?(\\d+M)?(\\d+W)?(\\d+D)?(T(\\d+H)?(\\d+M)?(\\d+S)?)?$",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "install https://github\\.com/Pika-Labs/Pika-Skills/?(?=$|\\s)",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "pytest(?![-.\\w])", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "Scripts\\\\activate(?!\\.ps1)", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
static ENTRIES: [support::Entry; 28usize] = [
    support::Entry {
        local: 0usize,
        index: 15152usize,
        id: "492b50897953d599",
        pattern: "([A-Z]?[a-z]+)|([A-Z]+(?![a-z]))",
        engine: "Python re",
        url: "https://github.com/Kumarravibhadram/chatbotcreation1/blob/f1828553c4e41eabeeb4490bec0304422f34a56c/venv/Lib/site-packages/setuptools/_vendor/jaraco/text/__init__.py#L314",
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
            "regex parse error:\n    ([A-Z]?[a-z]+)|([A-Z]+(?![a-z]))\n                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 15004usize,
        id: "901f8075ed49bf72",
        pattern: "(\\d*\\.?(?=\\d)\\d*)(byte|kb|mb|gb|tb)",
        engine: "Python re",
        url: "https://github.com/derek-zhang123/MxOnline/blob/4e3de31164734792a978c6760f2e0f0d97f97a53/DjangoUeditor/utils.py#L28",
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
            "regex parse error:\n    (\\d*\\.?(?=\\d)\\d*)(byte|kb|mb|gb|tb)\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 2922usize,
        id: "0ffe333f5453f035",
        pattern: "(^https?://)(seed\\d+)(?=\\.bitchute\\.com)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bitchute.py#L112",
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
            "regex parse error:\n    (^https?://)(seed\\d+)(?=\\.bitchute\\.com)\n                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 3710usize,
        id: "15c6ef4b164a275b",
        pattern: ":(?![\\\\/])",
        engine: "Python re",
        url: "https://github.com/pallets/flask/blob/d318b683471101618febed18996405ad26462110/src/flask/cli.py#L346",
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
            "regex parse error:\n    :(?![\\\\/])\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 4410usize,
        id: "246601d615732449",
        pattern: "<li data-item-id=[\"\\'][^>]+>\\s*<a href=[\"\\'](?![^\"\\'/]*?/merch)([^\"\\']+)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bandcamp.py#L534",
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
            "regex parse error:\n    <li data-item-id=[\"\\'][^>]+>\\s*<a href=[\"\\'](?![^\"\\'/]*?/merch)([^\"\\']+)\n                                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 6154usize,
        id: "2caad49de2752b16",
        pattern: "[a-zA-Z0-9._:\\-]+(?!=)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/contentviews/_view_xml_html.py#L23",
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
            "regex parse error:\n    [a-zA-Z0-9._:\\-]+(?!=)\n                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 6622usize,
        id: "540e38384d81cbc7",
        pattern: "\\.(?=\\s|$)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/texescape.py#L126",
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
            "regex parse error:\n    \\.(?=\\s|$)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 6943usize,
        id: "dbdb48983e82d3d5",
        pattern: "\\A\n(?:\n   (?P<fill>.)?\n   (?P<align>[<>=^])\n)?\n(?P<sign>[-+ ])?\n(?P<no_neg_0>z)?\n(?P<alt>\\#)?\n(?P<zeropad>0)?\n(?P<minimumwidth>\\d+)?\n(?P<thousands_sep>[,_])?\n(?:\\.\n    (?=[\\d,_])  # lookahead for digit or separator\n    (?P<precision>\\d+)?\n    (?P<frac_separators>[,_])?\n)?\n(?P<type>[eEfFgGn%])?\n\\z\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_pydecimal.py#L6149",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \\A\n 2: (?:\n 3:    (?P<fill>.)?\n 4:    (?P<align>[<>=^])\n 5: )?\n 6: (?P<sign>[-+ ])?\n 7: (?P<no_neg_0>z)?\n 8: (?P<alt>\\#)?\n 9: (?P<zeropad>0)?\n10: (?P<minimumwidth>\\d+)?\n11: (?P<thousands_sep>[,_])?\n12: (?:\\.\n13:     (?=[\\d,_])  # lookahead for digit or separator\n        ^^^\n14:     (?P<precision>\\d+)?\n15:     (?P<frac_separators>[,_])?\n16: )?\n17: (?P<type>[eEfFgGn%])?\n18: \\z\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7144usize,
        id: "7536ce5ec937b4fb",
        pattern: "\\A[a-zA-Z0-9](?:[a-zA-Z0-9]|-(?=[a-zA-Z0-9])){0,38}\\Z",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/codeartifact/login.py#L221",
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
            "regex parse error:\n    \\A[a-zA-Z0-9](?:[a-zA-Z0-9]|-(?=[a-zA-Z0-9])){0,38}\\Z\n                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 15354usize,
        id: "1284d12320811b7a",
        pattern: "\\]\\((?!\\./)(?!\\.\\./(?:library|concepts)/)(?!https?://)(?!#)([^)\\s]+\\.md)(#[^)]*)?\\)",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L651",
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
            "regex parse error:\n    \\]\\((?!\\./)(?!\\.\\./(?:library|concepts)/)(?!https?://)(?!#)([^)\\s]+\\.md)(#[^)]*)?\\)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 15360usize,
        id: "370395abbd7a69d8",
        pattern: "\\]\\((?!https?://)(?!#)([^)\\s#]+\\.md)(#[^)]*)?\\)",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L1077",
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
            "regex parse error:\n    \\]\\((?!https?://)(?!#)([^)\\s#]+\\.md)(#[^)]*)?\\)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 15555usize,
        id: "5ce0e3abd1d6326e",
        pattern: "\\]\\((?!https?:|mailto:|#)([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/SnowboardTechie/dotfiles/blob/e075ddee26e1934401bfe58be4f83a4333517b66/tests/test-adapted-agent-skills.py#L243",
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
            "regex parse error:\n    \\]\\((?!https?:|mailto:|#)([^)]+)\\)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 8192usize,
        id: "889b8b1fccd168df",
        pattern: "\\s*(?P<name>\\b[\\w$]+\\b)\\s*(@\\(@\\s*(?P<args>[\\w\\s,]*)\\s*@\\)@|)\\s*((result(\\s*@\\(@\\s*(?P<result>\\b[\\w$]+\\b)\\s*@\\)@|))|(bind\\s*@\\(@\\s*(?P<bind>(?:(?!@\\)@).)*)\\s*@\\)@))*\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L931",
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
            "regex parse error:\n    \\s*(?P<name>\\b[\\w$]+\\b)\\s*(@\\(@\\s*(?P<args>[\\w\\s,]*)\\s*@\\)@|)\\s*((result(\\s*@\\(@\\s*(?P<result>\\b[\\w$]+\\b)\\s*@\\)@|))|(bind\\s*@\\(@\\s*(?P<bind>(?:(?!@\\)@).)*)\\s*@\\)@))*\\s*\\Z\n                                                                                                                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 8199usize,
        id: "6ced3b0d97ed3c29",
        pattern: "\\s*(@\\(@\\s*(?!/)\\s*(?P<array>.*?)\\s*@\\)@\\s*\\*\\s*(?P<len>.*?)|(\\*\\s*(?P<len2>.*?)|)\\s*(@\\(@\\s*(?!/)\\s*(?P<array2>.*?)\\s*@\\)@|))\\s*(=\\s*(?P<init>.*?)|(@\\(@|)/\\s*(?P<init2>.*?)\\s*/(@\\)@|)|)\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1602",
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
            "regex parse error:\n    \\s*(@\\(@\\s*(?!/)\\s*(?P<array>.*?)\\s*@\\)@\\s*\\*\\s*(?P<len>.*?)|(\\*\\s*(?P<len2>.*?)|)\\s*(@\\(@\\s*(?!/)\\s*(?P<array2>.*?)\\s*@\\)@|))\\s*(=\\s*(?P<init>.*?)|(@\\(@|)/\\s*(?P<init2>.*?)\\s*/(@\\)@|)|)\\s*\\Z\n               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 8227usize,
        id: "945225b61a895da1",
        pattern: "\\s*:\\s*(?=[^{]+})",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/contentviews/_view_css.py#L40",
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
            "regex parse error:\n    \\s*:\\s*(?=[^{]+})\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 8290usize,
        id: "7a4350510ef22f47",
        pattern: "\\s*{\\s*(?!};)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/contentviews/_view_javascript.py#L23",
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
            "regex parse error:\n    \\s*{\\s*(?!};)\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 8419usize,
        id: "1d7b3d6b048c6809",
        pattern: "\\x5c(:[\\w\\$]*)(?![:\\w\\$])",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L270",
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
            "regex parse error:\n    \\x5c(:[\\w\\$]*)(?![:\\w\\$])\n                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 8569usize,
        id: "f5d120a7611052dc",
        pattern: "^\n    (\\d\\d?)            # day\n       (?:\\s+|[-\\/])\n    (\\w+)              # month\n        (?:\\s+|[-\\/])\n    (\\d+)              # year\n    (?:\n          (?:\\s+|:)    # separator before clock\n       (\\d\\d?):(\\d\\d)  # hour:min\n       (?::(\\d\\d))?    # optional seconds\n    )?                 # optional clock\n       \\s*\n    (?:\n       ([-+]?\\d{2,4}|(?![APap][Mm]\\b)[A-Za-z]+) # timezone\n       \\s*\n    )?\n    (?:\n       \\(\\w+\\)         # ASCII representation of timezone in parens.\n       \\s*\n    )?$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L212",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: ^\n 2:     (\\d\\d?)            # day\n 3:        (?:\\s+|[-\\/])\n 4:     (\\w+)              # month\n 5:         (?:\\s+|[-\\/])\n 6:     (\\d+)              # year\n 7:     (?:\n 8:           (?:\\s+|:)    # separator before clock\n 9:        (\\d\\d?):(\\d\\d)  # hour:min\n10:        (?::(\\d\\d))?    # optional seconds\n11:     )?                 # optional clock\n12:        \\s*\n13:     (?:\n14:        ([-+]?\\d{2,4}|(?![APap][Mm]\\b)[A-Za-z]+) # timezone\n                         ^^^\n15:        \\s*\n16:     )?\n17:     (?:\n18:        \\(\\w+\\)         # ASCII representation of timezone in parens.\n19:        \\s*\n20:     )?$\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 8753usize,
        id: "4a3e8fba26d5a693",
        pattern: "^(((?!\\.\\.).+::)|(\\.\\.\\s*sourcecode::(.*py.*)?)|(::))$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L142",
        dialect: "python",
        native: Some(native_count_18),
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
            "regex parse error:\n    ^(((?!\\.\\.).+::)|(\\.\\.\\s*sourcecode::(.*py.*)?)|(::))$\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 14908usize,
        id: "ed8f22d8b80256f0",
        pattern: "^(?!\\*\\* REJECT \\*\\*\\s+DO NOT USE THIS CANDIDATE NUMBER.*)",
        engine: "Python re",
        url: "https://github.com/cve-search/cve-search/blob/2e25b80902ae3dfe12c2671b249d69e7944d9748/web/home/utils.py#L31",
        dialect: "python",
        native: Some(native_count_19),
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
            "regex parse error:\n    ^(?!\\*\\* REJECT \\*\\*\\s+DO NOT USE THIS CANDIDATE NUMBER.*)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 9033usize,
        id: "78407e64f890660f",
        pattern: "^(?:(?P<days>-?\\d+) (days?, )?)?((?:(?P<hours>-?\\d+):)(?=\\d+:\\d+))?(?:(?P<minutes>-?\\d+):)?(?P<seconds>-?\\d+)(?:\\.(?P<microseconds>\\d{1,6})\\d{0,6})?$",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/v1/datetime_parse.py#L34",
        dialect: "python",
        native: Some(native_count_20),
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
            "regex parse error:\n    ^(?:(?P<days>-?\\d+) (days?, )?)?((?:(?P<hours>-?\\d+):)(?=\\d+:\\d+))?(?:(?P<minutes>-?\\d+):)?(?P<seconds>-?\\d+)(?:\\.(?P<microseconds>\\d{1,6})\\d{0,6})?$\n                                                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 9311usize,
        id: "5804952e5271b0e2",
        pattern: "^(?:sqlalchemy\\.(?!testing)|alembic\\.)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/langhelpers.py#L1932",
        dialect: "python",
        native: Some(native_count_21),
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
            "regex parse error:\n    ^(?:sqlalchemy\\.(?!testing)|alembic\\.)\n                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 10543usize,
        id: "bf7c5dadb26b6c90",
        pattern: "^::ffff:(?=\\d+.\\d+.\\d+.\\d+$)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/platform/pf.py#L14",
        dialect: "python",
        native: Some(native_count_22),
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
            "regex parse error:\n    ^::ffff:(?=\\d+.\\d+.\\d+.\\d+$)\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 15157usize,
        id: "cdb9711cc13198a2",
        pattern: "^_{0,2}(?!T[A-Z]|Type)[A-Z]+[a-z0-9]+(?:[A-Z][a-z0-9]+)*$",
        engine: "Python re",
        url: "https://github.com/commitgeist/nlw-expert/blob/15d4762df93c70f5fe39798e986c9fccb8c113b4/Lib/site-packages/pylint/checkers/base/name_checker/checker.py#L44",
        dialect: "python",
        native: Some(native_count_23),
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
            "regex parse error:\n    ^_{0,2}(?!T[A-Z]|Type)[A-Z]+[a-z0-9]+(?:[A-Z][a-z0-9]+)*$\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 15328usize,
        id: "d9de3a466251bcfc",
        pattern: "^P(?!$)(\\d+Y)?(\\d+M)?(\\d+W)?(\\d+D)?(T(\\d+H)?(\\d+M)?(\\d+S)?)?$",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L1039",
        dialect: "python",
        native: Some(native_count_24),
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
            "regex parse error:\n    ^P(?!$)(\\d+Y)?(\\d+M)?(\\d+W)?(\\d+D)?(T(\\d+H)?(\\d+M)?(\\d+S)?)?$\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 15230usize,
        id: "a752271d73db6617",
        pattern: "install https://github\\.com/Pika-Labs/Pika-Skills/?(?=$|\\s)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L359",
        dialect: "python",
        native: Some(native_count_25),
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
            "regex parse error:\n    install https://github\\.com/Pika-Labs/Pika-Skills/?(?=$|\\s)\n                                                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 13672usize,
        id: "d209421311ad3e9f",
        pattern: "pytest(?![-.\\w])",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/scripts/update-plugin-list.py#L157",
        dialect: "python",
        native: Some(native_count_26),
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
            "regex parse error:\n    pytest(?![-.\\w])\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 15547usize,
        id: "b59ffeef20542bf7",
        pattern: "Scripts\\\\activate(?!\\.ps1)",
        engine: "Python re",
        url: "https://github.com/DataBoar/data-boar/blob/5035197d88eb398aedd01249a3214bf7a2f23b43/tests/test_pester_harness.py#L47",
        dialect: "python",
        native: Some(native_count_27),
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
            "regex parse error:\n    Scripts\\\\activate(?!\\.ps1)\n                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_492b50897953d599(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_492B50897953D599,
        GROUP_NAME,
        "count_python_a_z_a_z_492b50897953d599"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_492b50897953d599)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_492b50897953d599)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_492b50897953d599)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_492b50897953d599)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_492b50897953d599)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_492b50897953d599)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_492b50897953d599)]
    #[bench::zero_run(args = (7usize), setup = setup_native_492b50897953d599)]
    #[bench::space_run(args = (8usize), setup = setup_native_492b50897953d599)]
    #[bench::newline_run(args = (9usize), setup = setup_native_492b50897953d599)]
    #[bench::alternating(args = (10usize), setup = setup_native_492b50897953d599)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_492b50897953d599)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_492b50897953d599)]
    fn native_492b50897953d599(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_492b50897953d599"
        );
        std::hint::black_box(result)
    }
    fn setup_native_901f8075ed49bf72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_901F8075ED49BF72,
        GROUP_NAME,
        "count_python_d_d_d_byte_901f8075ed49bf72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::space_run(args = (8usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::alternating(args = (10usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_901f8075ed49bf72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_901f8075ed49bf72)]
    fn native_901f8075ed49bf72(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_901f8075ed49bf72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ffe333f5453f035(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FFE333F5453F035,
        GROUP_NAME,
        "count_python_https_seed_d_bitchute_0ffe333f5453f035"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ffe333f5453f035)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ffe333f5453f035)]
    fn native_0ffe333f5453f035(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ffe333f5453f035"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15c6ef4b164a275b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15C6EF4B164A275B,
        GROUP_NAME,
        "count_python_pattern_15c6ef4b164a275b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::space_run(args = (8usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::alternating(args = (10usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15c6ef4b164a275b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15c6ef4b164a275b)]
    fn native_15c6ef4b164a275b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15c6ef4b164a275b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_246601d615732449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_246601D615732449,
        GROUP_NAME,
        "count_python_li_data_item_id_246601d615732449"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_246601d615732449)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_246601d615732449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_246601d615732449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_246601d615732449)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_246601d615732449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_246601d615732449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_246601d615732449)]
    #[bench::zero_run(args = (7usize), setup = setup_native_246601d615732449)]
    #[bench::space_run(args = (8usize), setup = setup_native_246601d615732449)]
    #[bench::newline_run(args = (9usize), setup = setup_native_246601d615732449)]
    #[bench::alternating(args = (10usize), setup = setup_native_246601d615732449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_246601d615732449)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_246601d615732449)]
    fn native_246601d615732449(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_246601d615732449"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2caad49de2752b16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CAAD49DE2752B16,
        GROUP_NAME,
        "count_python_a_za_z0_9_2caad49de2752b16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2caad49de2752b16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2caad49de2752b16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2caad49de2752b16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2caad49de2752b16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2caad49de2752b16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2caad49de2752b16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2caad49de2752b16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2caad49de2752b16)]
    #[bench::space_run(args = (8usize), setup = setup_native_2caad49de2752b16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2caad49de2752b16)]
    #[bench::alternating(args = (10usize), setup = setup_native_2caad49de2752b16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2caad49de2752b16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2caad49de2752b16)]
    fn native_2caad49de2752b16(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2caad49de2752b16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_540e38384d81cbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_540E38384D81CBC7, GROUP_NAME, "count_python_s_540e38384d81cbc7")]
    #[bench::empty(args = (0usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_540e38384d81cbc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_540e38384d81cbc7)]
    fn native_540e38384d81cbc7(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_540e38384d81cbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbdb48983e82d3d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBDB48983E82D3D5,
        GROUP_NAME,
        "count_python_a_p_fill_p_dbdb48983e82d3d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbdb48983e82d3d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbdb48983e82d3d5)]
    fn native_dbdb48983e82d3d5(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbdb48983e82d3d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7536ce5ec937b4fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7536CE5EC937B4FB,
        GROUP_NAME,
        "count_python_a_a_za_z0_7536ce5ec937b4fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7536ce5ec937b4fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7536ce5ec937b4fb)]
    fn native_7536ce5ec937b4fb(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7536ce5ec937b4fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1284d12320811b7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1284D12320811B7A,
        GROUP_NAME,
        "count_python_library_concepts_https_s_1284d12320811b7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1284d12320811b7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1284d12320811b7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1284d12320811b7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1284d12320811b7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1284d12320811b7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1284d12320811b7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1284d12320811b7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1284d12320811b7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1284d12320811b7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1284d12320811b7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1284d12320811b7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1284d12320811b7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1284d12320811b7a)]
    fn native_1284d12320811b7a(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1284d12320811b7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_370395abbd7a69d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_370395ABBD7A69D8,
        GROUP_NAME,
        "count_python_https_s_md_370395abbd7a69d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_370395abbd7a69d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_370395abbd7a69d8)]
    fn native_370395abbd7a69d8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_370395abbd7a69d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ce0e3abd1d6326e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CE0E3ABD1D6326E,
        GROUP_NAME,
        "count_python_https_mailto_5ce0e3abd1d6326e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ce0e3abd1d6326e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ce0e3abd1d6326e)]
    fn native_5ce0e3abd1d6326e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ce0e3abd1d6326e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_889b8b1fccd168df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_889B8B1FCCD168DF,
        GROUP_NAME,
        "count_python_s_p_name_b_889b8b1fccd168df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::space_run(args = (8usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::alternating(args = (10usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_889b8b1fccd168df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_889b8b1fccd168df)]
    fn native_889b8b1fccd168df(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_889b8b1fccd168df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ced3b0d97ed3c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CED3B0D97ED3C29,
        GROUP_NAME,
        "count_python_s_s_s_p_6ced3b0d97ed3c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ced3b0d97ed3c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ced3b0d97ed3c29)]
    fn native_6ced3b0d97ed3c29(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ced3b0d97ed3c29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_945225b61a895da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_945225B61A895DA1,
        GROUP_NAME,
        "count_python_s_s_945225b61a895da1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_945225b61a895da1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_945225b61a895da1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_945225b61a895da1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_945225b61a895da1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_945225b61a895da1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_945225b61a895da1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_945225b61a895da1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_945225b61a895da1)]
    #[bench::space_run(args = (8usize), setup = setup_native_945225b61a895da1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_945225b61a895da1)]
    #[bench::alternating(args = (10usize), setup = setup_native_945225b61a895da1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_945225b61a895da1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_945225b61a895da1)]
    fn native_945225b61a895da1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_945225b61a895da1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a4350510ef22f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A4350510EF22F47,
        GROUP_NAME,
        "count_python_s_s_7a4350510ef22f47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a4350510ef22f47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a4350510ef22f47)]
    fn native_7a4350510ef22f47(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a4350510ef22f47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d7b3d6b048c6809(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D7B3D6B048C6809,
        GROUP_NAME,
        "count_python_x5c_w_w_1d7b3d6b048c6809"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d7b3d6b048c6809)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d7b3d6b048c6809)]
    fn native_1d7b3d6b048c6809(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d7b3d6b048c6809"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5d120a7611052dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5D120A7611052DC,
        GROUP_NAME,
        "count_python_d_d_day_s_f5d120a7611052dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5d120a7611052dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5d120a7611052dc)]
    fn native_f5d120a7611052dc(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5d120a7611052dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a3e8fba26d5a693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A3E8FBA26D5A693,
        GROUP_NAME,
        "count_python_s_sourcecode_py_4a3e8fba26d5a693"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a3e8fba26d5a693)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a3e8fba26d5a693)]
    fn native_4a3e8fba26d5a693(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a3e8fba26d5a693"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed8f22d8b80256f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED8F22D8B80256F0,
        GROUP_NAME,
        "count_python_reject_s_do_not_ed8f22d8b80256f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed8f22d8b80256f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed8f22d8b80256f0)]
    fn native_ed8f22d8b80256f0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed8f22d8b80256f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78407e64f890660f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78407E64F890660F,
        GROUP_NAME,
        "count_python_p_days_d_days_78407e64f890660f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78407e64f890660f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78407e64f890660f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78407e64f890660f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78407e64f890660f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78407e64f890660f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78407e64f890660f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78407e64f890660f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78407e64f890660f)]
    #[bench::space_run(args = (8usize), setup = setup_native_78407e64f890660f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78407e64f890660f)]
    #[bench::alternating(args = (10usize), setup = setup_native_78407e64f890660f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78407e64f890660f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78407e64f890660f)]
    fn native_78407e64f890660f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78407e64f890660f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5804952e5271b0e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5804952E5271B0E2,
        GROUP_NAME,
        "count_python_sqlalchemy_testing_alembic_5804952e5271b0e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5804952e5271b0e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5804952e5271b0e2)]
    fn native_5804952e5271b0e2(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5804952e5271b0e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf7c5dadb26b6c90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF7C5DADB26B6C90,
        GROUP_NAME,
        "count_python_ffff_d_d_d_bf7c5dadb26b6c90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf7c5dadb26b6c90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf7c5dadb26b6c90)]
    fn native_bf7c5dadb26b6c90(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf7c5dadb26b6c90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdb9711cc13198a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDB9711CC13198A2,
        GROUP_NAME,
        "count_python_0_2_t_a_cdb9711cc13198a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdb9711cc13198a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdb9711cc13198a2)]
    fn native_cdb9711cc13198a2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdb9711cc13198a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9de3a466251bcfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9DE3A466251BCFC,
        GROUP_NAME,
        "count_python_p_d_y_d_d9de3a466251bcfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9de3a466251bcfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9de3a466251bcfc)]
    fn native_d9de3a466251bcfc(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9de3a466251bcfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a752271d73db6617(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A752271D73DB6617,
        GROUP_NAME,
        "count_python_install_https_github_com_a752271d73db6617"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a752271d73db6617)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a752271d73db6617)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a752271d73db6617)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a752271d73db6617)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a752271d73db6617)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a752271d73db6617)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a752271d73db6617)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a752271d73db6617)]
    #[bench::space_run(args = (8usize), setup = setup_native_a752271d73db6617)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a752271d73db6617)]
    #[bench::alternating(args = (10usize), setup = setup_native_a752271d73db6617)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a752271d73db6617)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a752271d73db6617)]
    fn native_a752271d73db6617(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a752271d73db6617"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d209421311ad3e9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D209421311AD3E9F,
        GROUP_NAME,
        "count_python_pytest_w_d209421311ad3e9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d209421311ad3e9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d209421311ad3e9f)]
    fn native_d209421311ad3e9f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d209421311ad3e9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b59ffeef20542bf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B59FFEEF20542BF7,
        GROUP_NAME,
        "count_python_scripts_activate_ps1_b59ffeef20542bf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b59ffeef20542bf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b59ffeef20542bf7)]
    fn native_b59ffeef20542bf7(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b59ffeef20542bf7"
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
                criterion::BenchmarkId::new(NATIVE_492B50897953D599.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_492b50897953d599(regime);
                    bencher.iter(|| native_492b50897953d599(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_901F8075ED49BF72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_901f8075ed49bf72(regime);
                    bencher.iter(|| native_901f8075ed49bf72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FFE333F5453F035.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ffe333f5453f035(regime);
                    bencher.iter(|| native_0ffe333f5453f035(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15C6EF4B164A275B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15c6ef4b164a275b(regime);
                    bencher.iter(|| native_15c6ef4b164a275b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_246601D615732449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_246601d615732449(regime);
                    bencher.iter(|| native_246601d615732449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CAAD49DE2752B16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2caad49de2752b16(regime);
                    bencher.iter(|| native_2caad49de2752b16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_540E38384D81CBC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_540e38384d81cbc7(regime);
                    bencher.iter(|| native_540e38384d81cbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBDB48983E82D3D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbdb48983e82d3d5(regime);
                    bencher.iter(|| native_dbdb48983e82d3d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7536CE5EC937B4FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7536ce5ec937b4fb(regime);
                    bencher.iter(|| native_7536ce5ec937b4fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1284D12320811B7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1284d12320811b7a(regime);
                    bencher.iter(|| native_1284d12320811b7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_370395ABBD7A69D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_370395abbd7a69d8(regime);
                    bencher.iter(|| native_370395abbd7a69d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CE0E3ABD1D6326E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ce0e3abd1d6326e(regime);
                    bencher.iter(|| native_5ce0e3abd1d6326e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_889B8B1FCCD168DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_889b8b1fccd168df(regime);
                    bencher.iter(|| native_889b8b1fccd168df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CED3B0D97ED3C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ced3b0d97ed3c29(regime);
                    bencher.iter(|| native_6ced3b0d97ed3c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_945225B61A895DA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_945225b61a895da1(regime);
                    bencher.iter(|| native_945225b61a895da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A4350510EF22F47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a4350510ef22f47(regime);
                    bencher.iter(|| native_7a4350510ef22f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D7B3D6B048C6809.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d7b3d6b048c6809(regime);
                    bencher.iter(|| native_1d7b3d6b048c6809(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5D120A7611052DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5d120a7611052dc(regime);
                    bencher.iter(|| native_f5d120a7611052dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A3E8FBA26D5A693.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a3e8fba26d5a693(regime);
                    bencher.iter(|| native_4a3e8fba26d5a693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED8F22D8B80256F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed8f22d8b80256f0(regime);
                    bencher.iter(|| native_ed8f22d8b80256f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78407E64F890660F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78407e64f890660f(regime);
                    bencher.iter(|| native_78407e64f890660f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5804952E5271B0E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5804952e5271b0e2(regime);
                    bencher.iter(|| native_5804952e5271b0e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF7C5DADB26B6C90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf7c5dadb26b6c90(regime);
                    bencher.iter(|| native_bf7c5dadb26b6c90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDB9711CC13198A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdb9711cc13198a2(regime);
                    bencher.iter(|| native_cdb9711cc13198a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9DE3A466251BCFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9de3a466251bcfc(regime);
                    bencher.iter(|| native_d9de3a466251bcfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A752271D73DB6617.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a752271d73db6617(regime);
                    bencher.iter(|| native_a752271d73db6617(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D209421311AD3E9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d209421311ad3e9f(regime);
                    bencher.iter(|| native_d209421311ad3e9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B59FFEEF20542BF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b59ffeef20542bf7(regime);
                    bencher.iter(|| native_b59ffeef20542bf7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_492B50897953D599 , NATIVE_901F8075ED49BF72 , NATIVE_0FFE333F5453F035 , NATIVE_15C6EF4B164A275B , NATIVE_246601D615732449 , NATIVE_2CAAD49DE2752B16 , NATIVE_540E38384D81CBC7 , NATIVE_DBDB48983E82D3D5 , NATIVE_7536CE5EC937B4FB , NATIVE_1284D12320811B7A , NATIVE_370395ABBD7A69D8 , NATIVE_5CE0E3ABD1D6326E , NATIVE_889B8B1FCCD168DF , NATIVE_6CED3B0D97ED3C29 , NATIVE_945225B61A895DA1 , NATIVE_7A4350510EF22F47 , NATIVE_1D7B3D6B048C6809 , NATIVE_F5D120A7611052DC , NATIVE_4A3E8FBA26D5A693 , NATIVE_ED8F22D8B80256F0 , NATIVE_78407E64F890660F , NATIVE_5804952E5271B0E2 , NATIVE_BF7C5DADB26B6C90 , NATIVE_CDB9711CC13198A2 , NATIVE_D9DE3A466251BCFC , NATIVE_A752271D73DB6617 , NATIVE_D209421311AD3E9F , NATIVE_B59FFEEF20542BF7] , } , } ,);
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
