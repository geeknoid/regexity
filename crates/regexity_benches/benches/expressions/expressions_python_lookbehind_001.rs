//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_lookbehind_001";
regexity::regex!(Native0, "(?<!\\\\)((?:\\\\\\\\)*)\\\\Z", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?<!\\\\)(?<!\\!)\\[(?P<text>.*?)\\]\\((?P<url>[^)\\s]+)(?:\\s+[\"\\'](?P<title>.*?)[\"\\'])?\\)(?:\\{(?P<attrs>[^}]*)\\})?",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?<!\\\\)(\\\"\\\"\\\"|''')", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?<!\\\\)(\\\\\\\\)*\\\\'", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?<!\\\\)(\\\\\\\\)*\\\\([nrt])", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?<!\\r)\\n", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?<!\\w)(?<!\\d\\.)([-+]?\\d+\\.(\\d+)?)(?!\\w)$",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?<!e)([j+-])", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?<!{)\\s*}(;)?\\s*", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?<=## Unreleased: mitmproxy next)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?<=,)[0-9\\s%]+(?=,)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?<=,)[0-9\\s%]+(?=\\))", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?<=.)([\\-+^]| +)(?=.)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?<=: )(.+?) \\((.+?)\\)", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?<=[:\\[,\\s])-Infinity(?=[,\\]}\\s])",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?<=[:\\[,\\s])Infinity(?=[,\\]}\\s])",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?<=[:\\[,\\s])NaN(?=[,\\]}\\s])",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?<=[?&])(videoI(d|D)|idVideo|bctid)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(?<=[?&])bckey", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?<=[@\\w\\d_])\\s*([*]|/)", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?<=[a-z])(?=[A-Z])", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(?<=\\()[0-9\\s%]+(?=,)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(?<=\\()\\w*\\,?\\s*", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "(?<=\\S)\\s+(?=\\S)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "(?<=\\n)\\s+", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(?<=\\nversion: ).*", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "(?<=\\x00)([-\\\\\\'\".`])", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "(?<=VERSION = \")[^\"]+", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?<=date-released: ).*", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "(?<={\\n)[\\s\\S]*(?=}\\n)", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?x)\n(  # match dict-referring - or any get item object - expression\n    .+\n)\n\\[   # open bracket\n\\s*  # and optional whitespace\n# Capture any number of serializable objects (e.g. \"a\", \"b\", 'c')\n# and slices\n((?:(?:\n    (?: # closed string\n        [uUbB]?  # string prefix (r not handled)\n        (?:\n            '(?:[^']|(?<!\\\\)\\\\')*'\n        |\n            \"(?:[^\"]|(?<!\\\\)\\\\\")*\"\n        )\n    )\n    |\n        # capture integers and slices\n        (?:[-+]?\\d+)?(?::(?:[-+]?\\d+)?){0,2}\n    |\n        # integer in bin/hex/oct notation\n        0[bBxXoO]_?(?:\\w|\\d)+\n    )\n    \\s*,\\s*\n)*)\n((?:\n    (?: # unclosed string\n        [uUbB]?  # string prefix (r not handled)\n        (?:\n            '(?:[^']|(?<!\\\\)\\\\')*\n            |\n            \"(?:[^\"]|(?<!\\\\)\\\\\")*\n        )\n    )\n    |\n        # unfinished integer\n        (?:[-+]?\\d+)\n    |\n        # integer in bin/hex/oct notation\n        0[bBxXoO]_?(?:\\w|\\d)+\n    )\n)?\n$\n",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(\\s+|(?<=\\s)(?::[a-z-]+:)?`\\S+|[^\\s\\w]*\\w+[a-zA-Z]-(?=\\w+[a-zA-Z])|(?<=[\\w\\!\\\"\\'\\&\\.\\,\\?])-{2,}(?=\\w))",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1175usize,
        id: "08f3837a593b95bb",
        pattern: "(?<!\\\\)((?:\\\\\\\\)*)\\\\Z",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/arrays/string_arrow.py#L81",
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
            "regex parse error:\n    (?<!\\\\)((?:\\\\\\\\)*)\\\\Z\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1179usize,
        id: "12487c507cd51c51",
        pattern: "(?<!\\\\)(?<!\\!)\\[(?P<text>.*?)\\]\\((?P<url>[^)\\s]+)(?:\\s+[\"\\'](?P<title>.*?)[\"\\'])?\\)(?:\\{(?P<attrs>[^}]*)\\})?",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L13",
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
            "regex parse error:\n    (?<!\\\\)(?<!\\!)\\[(?P<text>.*?)\\]\\((?P<url>[^)\\s]+)(?:\\s+[\"\\'](?P<title>.*?)[\"\\'])?\\)(?:\\{(?P<attrs>[^}]*)\\})?\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1182usize,
        id: "f33975295c53490e",
        pattern: "(?<!\\\\)(\\\"\\\"\\\"|''')",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L90",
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
            "regex parse error:\n    (?<!\\\\)(\\\"\\\"\\\"|''')\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1184usize,
        id: "d9608a659ccaeac6",
        pattern: "(?<!\\\\)(\\\\\\\\)*\\\\'",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/utils/strutils.py#L103",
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
            "regex parse error:\n    (?<!\\\\)(\\\\\\\\)*\\\\'\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1185usize,
        id: "ae0a3205096f421a",
        pattern: "(?<!\\\\)(\\\\\\\\)*\\\\([nrt])",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/utils/strutils.py#L105",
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
            "regex parse error:\n    (?<!\\\\)(\\\\\\\\)*\\\\([nrt])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1206usize,
        id: "955cd0939e39af9e",
        pattern: "(?<!\\r)\\n",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/packages/locker.py#L282",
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
            "regex parse error:\n    (?<!\\r)\\n\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1207usize,
        id: "6e5a9f55317462f0",
        pattern: "(?<!\\w)(?<!\\d\\.)([-+]?\\d+\\.(\\d+)?)(?!\\w)$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2632",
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
            "regex parse error:\n    (?<!\\w)(?<!\\d\\.)([-+]?\\d+\\.(\\d+)?)(?!\\w)$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1219usize,
        id: "dae53936b557df8c",
        pattern: "(?<!e)([j+-])",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/format.py#L1773",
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
            "regex parse error:\n    (?<!e)([j+-])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1221usize,
        id: "4ab072581d19fba7",
        pattern: "(?<!{)\\s*}(;)?\\s*",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/contentviews/_view_javascript.py#L25",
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
            "regex parse error:\n    (?<!{)\\s*}(;)?\\s*\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1225usize,
        id: "f8dc65f942f36c18",
        pattern: "(?<=## Unreleased: mitmproxy next)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/release/release.py#L75",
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
            "regex parse error:\n    (?<=## Unreleased: mitmproxy next)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1228usize,
        id: "838bada32e05c51a",
        pattern: "(?<=,)[0-9\\s%]+(?=,)",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/style_render.py#L2522",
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
            "regex parse error:\n    (?<=,)[0-9\\s%]+(?=,)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1229usize,
        id: "00ac0f46e49560b9",
        pattern: "(?<=,)[0-9\\s%]+(?=\\))",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/style_render.py#L2527",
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
            "regex parse error:\n    (?<=,)[0-9\\s%]+(?=\\))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1230usize,
        id: "e21f16189ed55349",
        pattern: "(?<=.)([\\-+^]| +)(?=.)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/roles.py#L486",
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
            "regex parse error:\n    (?<=.)([\\-+^]| +)(?=.)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1232usize,
        id: "3b0264564830d67f",
        pattern: "(?<=: )(.+?) \\((.+?)\\)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/puzzle/provider.py#L898",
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
            "regex parse error:\n    (?<=: )(.+?) \\((.+?)\\)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1238usize,
        id: "467980a177a3e8e1",
        pattern: "(?<=[:\\[,\\s])-Infinity(?=[,\\]}\\s])",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/exporters/exporter_executorch.py#L1057",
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
            "regex parse error:\n    (?<=[:\\[,\\s])-Infinity(?=[,\\]}\\s])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1239usize,
        id: "0ea65adf1afa25a6",
        pattern: "(?<=[:\\[,\\s])Infinity(?=[,\\]}\\s])",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/exporters/exporter_executorch.py#L1058",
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
            "regex parse error:\n    (?<=[:\\[,\\s])Infinity(?=[,\\]}\\s])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 1240usize,
        id: "9b06b754c04430c7",
        pattern: "(?<=[:\\[,\\s])NaN(?=[,\\]}\\s])",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/exporters/exporter_executorch.py#L1059",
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
            "regex parse error:\n    (?<=[:\\[,\\s])NaN(?=[,\\]}\\s])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 1244usize,
        id: "043d0de23a236a2d",
        pattern: "(?<=[?&])(videoI(d|D)|idVideo|bctid)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L445",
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
            "regex parse error:\n    (?<=[?&])(videoI(d|D)|idVideo|bctid)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1245usize,
        id: "e5a02485c35a7fcb",
        pattern: "(?<=[?&])bckey",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L447",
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
            "regex parse error:\n    (?<=[?&])bckey\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1246usize,
        id: "0441931b3c7c4e03",
        pattern: "(?<=[@\\w\\d_])\\s*([*]|/)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1408",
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
            "regex parse error:\n    (?<=[@\\w\\d_])\\s*([*]|/)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1252usize,
        id: "3dfc0d2a11d9d9b7",
        pattern: "(?<=[a-z])(?=[A-Z])",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/downloader/common.py#L119",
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
            "regex parse error:\n    (?<=[a-z])(?=[A-Z])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1254usize,
        id: "15a60e3035fd8ac0",
        pattern: "(?<=\\()[0-9\\s%]+(?=,)",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/style_render.py#L2520",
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
            "regex parse error:\n    (?<=\\()[0-9\\s%]+(?=,)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1255usize,
        id: "05d52e8a534abae5",
        pattern: "(?<=\\()\\w*\\,?\\s*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/calltip.py#L150",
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
            "regex parse error:\n    (?<=\\()\\w*\\,?\\s*\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1258usize,
        id: "e0b63b1211be244d",
        pattern: "(?<=\\S)\\s+(?=\\S)",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/utils/text.py#L180",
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
            "regex parse error:\n    (?<=\\S)\\s+(?=\\S)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1266usize,
        id: "41bfba1209e9fd5a",
        pattern: "(?<=\\n)\\s+",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/debugger.py#L188",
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
            "regex parse error:\n    (?<=\\n)\\s+\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 1267usize,
        id: "12cdf3c362eb3ab8",
        pattern: "(?<=\\nversion: ).*",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/release/prepare.py#L128",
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
            "regex parse error:\n    (?<=\\nversion: ).*\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1274usize,
        id: "1782825a90878993",
        pattern: "(?<=\\x00)([-\\\\\\'\".`])",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/transforms/__init__.py#L411",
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
            "regex parse error:\n    (?<=\\x00)([-\\\\\\'\".`])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1235usize,
        id: "acbd181d9885cfc4",
        pattern: "(?<=VERSION = \")[^\"]+",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/release/release.py#L93",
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
            "regex parse error:\n    (?<=VERSION = \")[^\"]+\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1302usize,
        id: "48fc2a206cfe41b6",
        pattern: "(?<=date-released: ).*",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/release/prepare.py#L129",
        dialect: "python",
        native: Some(native_count_28),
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
            "regex parse error:\n    (?<=date-released: ).*\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 1306usize,
        id: "48d54b269b5a927b",
        pattern: "(?<={\\n)[\\s\\S]*(?=}\\n)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/utils/emoji.py#L1886",
        dialect: "python",
        native: Some(native_count_29),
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
            "regex parse error:\n    (?<={\\n)[\\s\\S]*(?=}\\n)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 1761usize,
        id: "2ce49e250fcfa47e",
        pattern: "(?x)\n(  # match dict-referring - or any get item object - expression\n    .+\n)\n\\[   # open bracket\n\\s*  # and optional whitespace\n# Capture any number of serializable objects (e.g. \"a\", \"b\", 'c')\n# and slices\n((?:(?:\n    (?: # closed string\n        [uUbB]?  # string prefix (r not handled)\n        (?:\n            '(?:[^']|(?<!\\\\)\\\\')*'\n        |\n            \"(?:[^\"]|(?<!\\\\)\\\\\")*\"\n        )\n    )\n    |\n        # capture integers and slices\n        (?:[-+]?\\d+)?(?::(?:[-+]?\\d+)?){0,2}\n    |\n        # integer in bin/hex/oct notation\n        0[bBxXoO]_?(?:\\w|\\d)+\n    )\n    \\s*,\\s*\n)*)\n((?:\n    (?: # unclosed string\n        [uUbB]?  # string prefix (r not handled)\n        (?:\n            '(?:[^']|(?<!\\\\)\\\\')*\n            |\n            \"(?:[^\"]|(?<!\\\\)\\\\\")*\n        )\n    )\n    |\n        # unfinished integer\n        (?:[-+]?\\d+)\n    |\n        # integer in bin/hex/oct notation\n        0[bBxXoO]_?(?:\\w|\\d)+\n    )\n)?\n$\n",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L1897",
        dialect: "python",
        native: Some(native_count_30),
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: (?x)\n 2: (  # match dict-referring - or any get item object - expression\n 3:     .+\n 4: )\n 5: \\[   # open bracket\n 6: \\s*  # and optional whitespace\n 7: # Capture any number of serializable objects (e.g. \"a\", \"b\", 'c')\n 8: # and slices\n 9: ((?:(?:\n10:     (?: # closed string\n11:         [uUbB]?  # string prefix (r not handled)\n12:         (?:\n13:             '(?:[^']|(?<!\\\\)\\\\')*'\n                         ^^^^\n14:         |\n15:             \"(?:[^\"]|(?<!\\\\)\\\\\")*\"\n16:         )\n17:     )\n18:     |\n19:         # capture integers and slices\n20:         (?:[-+]?\\d+)?(?::(?:[-+]?\\d+)?){0,2}\n21:     |\n22:         # integer in bin/hex/oct notation\n23:         0[bBxXoO]_?(?:\\w|\\d)+\n24:     )\n25:     \\s*,\\s*\n26: )*)\n27: ((?:\n28:     (?: # unclosed string\n29:         [uUbB]?  # string prefix (r not handled)\n30:         (?:\n31:             '(?:[^']|(?<!\\\\)\\\\')*\n32:             |\n33:             \"(?:[^\"]|(?<!\\\\)\\\\\")*\n34:         )\n35:     )\n36:     |\n37:         # unfinished integer\n38:         (?:[-+]?\\d+)\n39:     |\n40:         # integer in bin/hex/oct notation\n41:         0[bBxXoO]_?(?:\\w|\\d)+\n42:     )\n43: )?\n44: $\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 2838usize,
        id: "5d9f68c0e930c42b",
        pattern: "(\\s+|(?<=\\s)(?::[a-z-]+:)?`\\S+|[^\\s\\w]*\\w+[a-zA-Z]-(?=\\w+[a-zA-Z])|(?<=[\\w\\!\\\"\\'\\&\\.\\,\\?])-{2,}(?=\\w))",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/bcdoc/textwriter.py#L21",
        dialect: "python",
        native: Some(native_count_31),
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
            "regex parse error:\n    (\\s+|(?<=\\s)(?::[a-z-]+:)?`\\S+|[^\\s\\w]*\\w+[a-zA-Z]-(?=\\w+[a-zA-Z])|(?<=[\\w\\!\\\"\\'\\&\\.\\,\\?])-{2,}(?=\\w))\n         ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_08f3837a593b95bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_08F3837A593B95BB, GROUP_NAME, "count_python_z_08f3837a593b95bb")]
    #[bench::empty(args = (0usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08f3837a593b95bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08f3837a593b95bb)]
    fn native_08f3837a593b95bb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08f3837a593b95bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12487c507cd51c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12487C507CD51C51,
        GROUP_NAME,
        "count_python_p_text_p_url_12487c507cd51c51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12487c507cd51c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12487c507cd51c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12487c507cd51c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12487c507cd51c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12487c507cd51c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12487c507cd51c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12487c507cd51c51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12487c507cd51c51)]
    #[bench::space_run(args = (8usize), setup = setup_native_12487c507cd51c51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12487c507cd51c51)]
    #[bench::alternating(args = (10usize), setup = setup_native_12487c507cd51c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12487c507cd51c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12487c507cd51c51)]
    fn native_12487c507cd51c51(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12487c507cd51c51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f33975295c53490e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F33975295C53490E,
        GROUP_NAME,
        "count_python_pattern_f33975295c53490e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f33975295c53490e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f33975295c53490e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f33975295c53490e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f33975295c53490e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f33975295c53490e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f33975295c53490e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f33975295c53490e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f33975295c53490e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f33975295c53490e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f33975295c53490e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f33975295c53490e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f33975295c53490e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f33975295c53490e)]
    fn native_f33975295c53490e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f33975295c53490e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9608a659ccaeac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9608A659CCAEAC6,
        GROUP_NAME,
        "count_python_pattern_d9608a659ccaeac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9608a659ccaeac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9608a659ccaeac6)]
    fn native_d9608a659ccaeac6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9608a659ccaeac6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae0a3205096f421a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE0A3205096F421A,
        GROUP_NAME,
        "count_python_nrt_ae0a3205096f421a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae0a3205096f421a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae0a3205096f421a)]
    fn native_ae0a3205096f421a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae0a3205096f421a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_955cd0939e39af9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_955CD0939E39AF9E,
        GROUP_NAME,
        "count_python_r_n_955cd0939e39af9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_955cd0939e39af9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_955cd0939e39af9e)]
    fn native_955cd0939e39af9e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_955cd0939e39af9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e5a9f55317462f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E5A9F55317462F0,
        GROUP_NAME,
        "count_python_w_d_d_d_6e5a9f55317462f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e5a9f55317462f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e5a9f55317462f0)]
    fn native_6e5a9f55317462f0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e5a9f55317462f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dae53936b557df8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAE53936B557DF8C,
        GROUP_NAME,
        "count_python_e_j_dae53936b557df8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dae53936b557df8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dae53936b557df8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dae53936b557df8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dae53936b557df8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dae53936b557df8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dae53936b557df8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dae53936b557df8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dae53936b557df8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_dae53936b557df8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dae53936b557df8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_dae53936b557df8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dae53936b557df8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dae53936b557df8c)]
    fn native_dae53936b557df8c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dae53936b557df8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ab072581d19fba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AB072581D19FBA7,
        GROUP_NAME,
        "count_python_s_s_4ab072581d19fba7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ab072581d19fba7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ab072581d19fba7)]
    fn native_4ab072581d19fba7(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ab072581d19fba7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8dc65f942f36c18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8DC65F942F36C18,
        GROUP_NAME,
        "count_python_unreleased_mitmproxy_next_f8dc65f942f36c18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8dc65f942f36c18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8dc65f942f36c18)]
    fn native_f8dc65f942f36c18(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8dc65f942f36c18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_838bada32e05c51a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_838BADA32E05C51A,
        GROUP_NAME,
        "count_python_0_9_s_838bada32e05c51a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_838bada32e05c51a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_838bada32e05c51a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_838bada32e05c51a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_838bada32e05c51a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_838bada32e05c51a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_838bada32e05c51a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_838bada32e05c51a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_838bada32e05c51a)]
    #[bench::space_run(args = (8usize), setup = setup_native_838bada32e05c51a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_838bada32e05c51a)]
    #[bench::alternating(args = (10usize), setup = setup_native_838bada32e05c51a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_838bada32e05c51a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_838bada32e05c51a)]
    fn native_838bada32e05c51a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_838bada32e05c51a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00ac0f46e49560b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00AC0F46E49560B9,
        GROUP_NAME,
        "count_python_0_9_s_00ac0f46e49560b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00ac0f46e49560b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00ac0f46e49560b9)]
    fn native_00ac0f46e49560b9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00ac0f46e49560b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e21f16189ed55349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E21F16189ED55349,
        GROUP_NAME,
        "count_python_pattern_e21f16189ed55349"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e21f16189ed55349)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e21f16189ed55349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e21f16189ed55349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e21f16189ed55349)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e21f16189ed55349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e21f16189ed55349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e21f16189ed55349)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e21f16189ed55349)]
    #[bench::space_run(args = (8usize), setup = setup_native_e21f16189ed55349)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e21f16189ed55349)]
    #[bench::alternating(args = (10usize), setup = setup_native_e21f16189ed55349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e21f16189ed55349)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e21f16189ed55349)]
    fn native_e21f16189ed55349(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e21f16189ed55349"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b0264564830d67f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B0264564830D67F,
        GROUP_NAME,
        "count_python_pattern_3b0264564830d67f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b0264564830d67f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b0264564830d67f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b0264564830d67f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b0264564830d67f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b0264564830d67f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b0264564830d67f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b0264564830d67f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b0264564830d67f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b0264564830d67f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b0264564830d67f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b0264564830d67f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b0264564830d67f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b0264564830d67f)]
    fn native_3b0264564830d67f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b0264564830d67f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_467980a177a3e8e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_467980A177A3E8E1,
        GROUP_NAME,
        "count_python_s_infinity_s_467980a177a3e8e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_467980a177a3e8e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_467980a177a3e8e1)]
    fn native_467980a177a3e8e1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_467980a177a3e8e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ea65adf1afa25a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EA65ADF1AFA25A6,
        GROUP_NAME,
        "count_python_s_infinity_s_0ea65adf1afa25a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ea65adf1afa25a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ea65adf1afa25a6)]
    fn native_0ea65adf1afa25a6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ea65adf1afa25a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b06b754c04430c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B06B754C04430C7,
        GROUP_NAME,
        "count_python_s_nan_s_9b06b754c04430c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b06b754c04430c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b06b754c04430c7)]
    fn native_9b06b754c04430c7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b06b754c04430c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_043d0de23a236a2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_043D0DE23A236A2D,
        GROUP_NAME,
        "count_python_videoi_d_d_idvideo_043d0de23a236a2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_043d0de23a236a2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_043d0de23a236a2d)]
    fn native_043d0de23a236a2d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_043d0de23a236a2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5a02485c35a7fcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5A02485C35A7FCB,
        GROUP_NAME,
        "count_python_bckey_e5a02485c35a7fcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5a02485c35a7fcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5a02485c35a7fcb)]
    fn native_e5a02485c35a7fcb(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5a02485c35a7fcb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0441931b3c7c4e03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0441931B3C7C4E03,
        GROUP_NAME,
        "count_python_w_d_s_0441931b3c7c4e03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::space_run(args = (8usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::alternating(args = (10usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0441931b3c7c4e03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0441931b3c7c4e03)]
    fn native_0441931b3c7c4e03(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0441931b3c7c4e03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dfc0d2a11d9d9b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DFC0D2A11D9D9B7,
        GROUP_NAME,
        "count_python_a_z_a_z_3dfc0d2a11d9d9b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dfc0d2a11d9d9b7)]
    fn native_3dfc0d2a11d9d9b7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dfc0d2a11d9d9b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15a60e3035fd8ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15A60E3035FD8AC0,
        GROUP_NAME,
        "count_python_0_9_s_15a60e3035fd8ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15a60e3035fd8ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15a60e3035fd8ac0)]
    fn native_15a60e3035fd8ac0(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15a60e3035fd8ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05d52e8a534abae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05D52E8A534ABAE5,
        GROUP_NAME,
        "count_python_w_s_05d52e8a534abae5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::space_run(args = (8usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::alternating(args = (10usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05d52e8a534abae5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05d52e8a534abae5)]
    fn native_05d52e8a534abae5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05d52e8a534abae5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0b63b1211be244d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0B63B1211BE244D,
        GROUP_NAME,
        "count_python_s_s_s_e0b63b1211be244d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0b63b1211be244d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0b63b1211be244d)]
    fn native_e0b63b1211be244d(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0b63b1211be244d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41bfba1209e9fd5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41BFBA1209E9FD5A,
        GROUP_NAME,
        "count_python_n_s_41bfba1209e9fd5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41bfba1209e9fd5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41bfba1209e9fd5a)]
    fn native_41bfba1209e9fd5a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41bfba1209e9fd5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12cdf3c362eb3ab8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12CDF3C362EB3AB8,
        GROUP_NAME,
        "count_python_nversion_12cdf3c362eb3ab8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::space_run(args = (8usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::alternating(args = (10usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12cdf3c362eb3ab8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12cdf3c362eb3ab8)]
    fn native_12cdf3c362eb3ab8(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12cdf3c362eb3ab8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1782825a90878993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1782825A90878993,
        GROUP_NAME,
        "count_python_x00_1782825a90878993"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1782825a90878993)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1782825a90878993)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1782825a90878993)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1782825a90878993)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1782825a90878993)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1782825a90878993)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1782825a90878993)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1782825a90878993)]
    #[bench::space_run(args = (8usize), setup = setup_native_1782825a90878993)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1782825a90878993)]
    #[bench::alternating(args = (10usize), setup = setup_native_1782825a90878993)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1782825a90878993)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1782825a90878993)]
    fn native_1782825a90878993(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1782825a90878993"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acbd181d9885cfc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACBD181D9885CFC4,
        GROUP_NAME,
        "count_python_version_acbd181d9885cfc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acbd181d9885cfc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acbd181d9885cfc4)]
    fn native_acbd181d9885cfc4(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acbd181d9885cfc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48fc2a206cfe41b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48FC2A206CFE41B6,
        GROUP_NAME,
        "count_python_date_released_48fc2a206cfe41b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48fc2a206cfe41b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48fc2a206cfe41b6)]
    fn native_48fc2a206cfe41b6(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48fc2a206cfe41b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48d54b269b5a927b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48D54B269B5A927B,
        GROUP_NAME,
        "count_python_n_s_s_n_48d54b269b5a927b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::space_run(args = (8usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::alternating(args = (10usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48d54b269b5a927b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48d54b269b5a927b)]
    fn native_48d54b269b5a927b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48d54b269b5a927b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ce49e250fcfa47e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CE49E250FCFA47E,
        GROUP_NAME,
        "count_python_x_match_dict_referring_2ce49e250fcfa47e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ce49e250fcfa47e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ce49e250fcfa47e)]
    fn native_2ce49e250fcfa47e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ce49e250fcfa47e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d9f68c0e930c42b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D9F68C0E930C42B,
        GROUP_NAME,
        "count_python_s_s_a_z_5d9f68c0e930c42b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d9f68c0e930c42b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d9f68c0e930c42b)]
    fn native_5d9f68c0e930c42b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d9f68c0e930c42b"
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
                criterion::BenchmarkId::new(NATIVE_08F3837A593B95BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08f3837a593b95bb(regime);
                    bencher.iter(|| native_08f3837a593b95bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12487C507CD51C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12487c507cd51c51(regime);
                    bencher.iter(|| native_12487c507cd51c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F33975295C53490E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f33975295c53490e(regime);
                    bencher.iter(|| native_f33975295c53490e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9608A659CCAEAC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9608a659ccaeac6(regime);
                    bencher.iter(|| native_d9608a659ccaeac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE0A3205096F421A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae0a3205096f421a(regime);
                    bencher.iter(|| native_ae0a3205096f421a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_955CD0939E39AF9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_955cd0939e39af9e(regime);
                    bencher.iter(|| native_955cd0939e39af9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E5A9F55317462F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e5a9f55317462f0(regime);
                    bencher.iter(|| native_6e5a9f55317462f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAE53936B557DF8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dae53936b557df8c(regime);
                    bencher.iter(|| native_dae53936b557df8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AB072581D19FBA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ab072581d19fba7(regime);
                    bencher.iter(|| native_4ab072581d19fba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8DC65F942F36C18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8dc65f942f36c18(regime);
                    bencher.iter(|| native_f8dc65f942f36c18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_838BADA32E05C51A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_838bada32e05c51a(regime);
                    bencher.iter(|| native_838bada32e05c51a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00AC0F46E49560B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00ac0f46e49560b9(regime);
                    bencher.iter(|| native_00ac0f46e49560b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E21F16189ED55349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e21f16189ed55349(regime);
                    bencher.iter(|| native_e21f16189ed55349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B0264564830D67F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b0264564830d67f(regime);
                    bencher.iter(|| native_3b0264564830d67f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_467980A177A3E8E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_467980a177a3e8e1(regime);
                    bencher.iter(|| native_467980a177a3e8e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EA65ADF1AFA25A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ea65adf1afa25a6(regime);
                    bencher.iter(|| native_0ea65adf1afa25a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B06B754C04430C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b06b754c04430c7(regime);
                    bencher.iter(|| native_9b06b754c04430c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_043D0DE23A236A2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_043d0de23a236a2d(regime);
                    bencher.iter(|| native_043d0de23a236a2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5A02485C35A7FCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5a02485c35a7fcb(regime);
                    bencher.iter(|| native_e5a02485c35a7fcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0441931B3C7C4E03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0441931b3c7c4e03(regime);
                    bencher.iter(|| native_0441931b3c7c4e03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DFC0D2A11D9D9B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dfc0d2a11d9d9b7(regime);
                    bencher.iter(|| native_3dfc0d2a11d9d9b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15A60E3035FD8AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15a60e3035fd8ac0(regime);
                    bencher.iter(|| native_15a60e3035fd8ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05D52E8A534ABAE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05d52e8a534abae5(regime);
                    bencher.iter(|| native_05d52e8a534abae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0B63B1211BE244D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0b63b1211be244d(regime);
                    bencher.iter(|| native_e0b63b1211be244d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41BFBA1209E9FD5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41bfba1209e9fd5a(regime);
                    bencher.iter(|| native_41bfba1209e9fd5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12CDF3C362EB3AB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12cdf3c362eb3ab8(regime);
                    bencher.iter(|| native_12cdf3c362eb3ab8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1782825A90878993.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1782825a90878993(regime);
                    bencher.iter(|| native_1782825a90878993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACBD181D9885CFC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acbd181d9885cfc4(regime);
                    bencher.iter(|| native_acbd181d9885cfc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48FC2A206CFE41B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48fc2a206cfe41b6(regime);
                    bencher.iter(|| native_48fc2a206cfe41b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48D54B269B5A927B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48d54b269b5a927b(regime);
                    bencher.iter(|| native_48d54b269b5a927b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CE49E250FCFA47E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ce49e250fcfa47e(regime);
                    bencher.iter(|| native_2ce49e250fcfa47e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D9F68C0E930C42B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d9f68c0e930c42b(regime);
                    bencher.iter(|| native_5d9f68c0e930c42b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_08F3837A593B95BB , NATIVE_12487C507CD51C51 , NATIVE_F33975295C53490E , NATIVE_D9608A659CCAEAC6 , NATIVE_AE0A3205096F421A , NATIVE_955CD0939E39AF9E , NATIVE_6E5A9F55317462F0 , NATIVE_DAE53936B557DF8C , NATIVE_4AB072581D19FBA7 , NATIVE_F8DC65F942F36C18 , NATIVE_838BADA32E05C51A , NATIVE_00AC0F46E49560B9 , NATIVE_E21F16189ED55349 , NATIVE_3B0264564830D67F , NATIVE_467980A177A3E8E1 , NATIVE_0EA65ADF1AFA25A6 , NATIVE_9B06B754C04430C7 , NATIVE_043D0DE23A236A2D , NATIVE_E5A02485C35A7FCB , NATIVE_0441931B3C7C4E03 , NATIVE_3DFC0D2A11D9D9B7 , NATIVE_15A60E3035FD8AC0 , NATIVE_05D52E8A534ABAE5 , NATIVE_E0B63B1211BE244D , NATIVE_41BFBA1209E9FD5A , NATIVE_12CDF3C362EB3AB8 , NATIVE_1782825A90878993 , NATIVE_ACBD181D9885CFC4 , NATIVE_48FC2A206CFE41B6 , NATIVE_48D54B269B5A927B , NATIVE_2CE49E250FCFA47E , NATIVE_5D9F68C0E930C42B] , } , } ,);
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
