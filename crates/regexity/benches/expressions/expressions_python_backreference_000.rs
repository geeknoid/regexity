//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_backreference_000";
regexity::regex!(Native0, "(.)\\1{2,}", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?x)\n                <meta\\s+\n                    (?:property|itemprop)=([\\'\"])(?:og:video|embedURL)\\1[^>]+\n                    content=([\\'\"])(?P<url>https?://(?:secure|c)\\.brightcove.com/(?:(?!\\2).)+)\\2\n            ",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?x)\n(?P<location>^.*)(?:^|/)\n(?P<name>\n    (?P<shortname>\\w+).framework/\n    (?:Versions/(?P<version>[^/]+)/)?\n    (?P=shortname)\n    (?:_(?P<suffix>[^_]+))?\n)$\n",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?is)</span></li></ul><script[^>]+type=([\"\\']?)application/ld\\+json\\1[^>]*>(?P<json_ld>.+?)</script>",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?is)<span\\s*class=\"com-m-Thumbnail__image\">(?:</span>)?<script[^>]+type=([\"\\']?)application/ld\\+json\\1[^>]*>(?P<json_ld>.+?)</script>",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?P<attribute>content|background|[\\w-]*-image):[ ]*(-webkit-)?image-set\\((?P<images>(\\s*,?\\s*url\\((?P<quote>\"|\\'|)[^\"\\'()]*(?P=quote)\\)[ ]*[0-9.]*x)*)\\)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(['\"])(.*?)\\1", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "([^a-zA-Z0-9])\\1{3,}", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "([uU]?[rR]?)(\"\"\"|\"|\\'\\'\\'|\\')((\\\\.|.)*?)\\2",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(\\w+)\\s*=\\s*([\\'\"])(.*?)\\2",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "<iframe[^>]+src=([\"\\'])((?:https?:)?//players\\.brightcove\\.net/\\d+/[^/]+/index\\.html.+?)\\1",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "<iframe[^>]+src=([\\'\"])((?:https?:)?//link\\.brightcove\\.com/services/player/(?!\\1).+)\\1",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "[0-9a-f]{2}([-:])[0-9a-f]{2}(\\1[0-9a-f]{2}){4}$",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\s*,?\\s*url\\((?P<quote>\"|\\'|)[^\"\\'()]*(?P=quote)\\)[ ]*(?P<scale>[0-9.]*x)",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^([\"\\'`])(.+)\\1$|^\\[(.+)\\]$",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^([^\\s=]+)\\s*=\\s*(?:(['\\\"])(.*?)\\2|(\\S*))$",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^(\\'|\")(?P<fname>.*?)\\1$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "data-playable=([\"\\'])({.+?})\\1",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "file\\s*=\\s*([\"\\'])(.+?)\\1", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
static ENTRIES: [support::Entry; 19usize] = [
    support::Entry {
        local: 0usize,
        index: 630usize,
        id: "ac137b756a263b3b",
        pattern: "(.)\\1{2,}",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bertweet/tokenization_bertweet.py#L667",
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
            "regex parse error:\n    (.)\\1{2,}\n       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1756usize,
        id: "c44fdb11b70b9539",
        pattern: "(?x)\n                <meta\\s+\n                    (?:property|itemprop)=([\\'\"])(?:og:video|embedURL)\\1[^>]+\n                    content=([\\'\"])(?P<url>https?://(?:secure|c)\\.brightcove.com/(?:(?!\\2).)+)\\2\n            ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L405",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?x)\n2:                 <meta\\s+\n3:                     (?:property|itemprop)=([\\'\"])(?:og:video|embedURL)\\1[^>]+\n                                                                         ^^\n4:                     content=([\\'\"])(?P<url>https?://(?:secure|c)\\.brightcove.com/(?:(?!\\2).)+)\\2\n5:             \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1762usize,
        id: "fa3e990cf7c89033",
        pattern: "(?x)\n(?P<location>^.*)(?:^|/)\n(?P<name>\n    (?P<shortname>\\w+).framework/\n    (?:Versions/(?P<version>[^/]+)/)?\n    (?P=shortname)\n    (?:_(?P<suffix>[^_]+))?\n)$\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/ctypes/macholib/framework.py#L9",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?x)\n2: (?P<location>^.*)(?:^|/)\n3: (?P<name>\n4:     (?P<shortname>\\w+).framework/\n5:     (?:Versions/(?P<version>[^/]+)/)?\n6:     (?P=shortname)\n         ^\n7:     (?:_(?P<suffix>[^_]+))?\n8: )$\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1628usize,
        id: "97f8d74802df6de8",
        pattern: "(?is)</span></li></ul><script[^>]+type=([\"\\']?)application/ld\\+json\\1[^>]*>(?P<json_ld>.+?)</script>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abematv.py#L219",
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
            "regex parse error:\n    (?is)</span></li></ul><script[^>]+type=([\"\\']?)application/ld\\+json\\1[^>]*>(?P<json_ld>.+?)</script>\n                                                                       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1629usize,
        id: "0663dff63139e37c",
        pattern: "(?is)<span\\s*class=\"com-m-Thumbnail__image\">(?:</span>)?<script[^>]+type=([\"\\']?)application/ld\\+json\\1[^>]*>(?P<json_ld>.+?)</script>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abematv.py#L301",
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
            "regex parse error:\n    (?is)<span\\s*class=\"com-m-Thumbnail__image\">(?:</span>)?<script[^>]+type=([\"\\']?)application/ld\\+json\\1[^>]*>(?P<json_ld>.+?)</script>\n                                                                                                         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 15057usize,
        id: "8fb5fc5e78c5a7d7",
        pattern: "(?P<attribute>content|background|[\\w-]*-image):[ ]*(-webkit-)?image-set\\((?P<images>(\\s*,?\\s*url\\((?P<quote>\"|\\'|)[^\"\\'()]*(?P=quote)\\)[ ]*[0-9.]*x)*)\\)",
        engine: "Python re",
        url: "https://github.com/chromium/chromium/blob/a413695c9e8775c699e00b9011396c77c272419b/tools/grit/grit/gather/chrome_html.py#L43",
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
            "regex parse error:\n    (?P<attribute>content|background|[\\w-]*-image):[ ]*(-webkit-)?image-set\\((?P<images>(\\s*,?\\s*url\\((?P<quote>\"|\\'|)[^\"\\'()]*(?P=quote)\\)[ ]*[0-9.]*x)*)\\)\n                                                                                                                                 ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 15333usize,
        id: "5f2d7916ddbba422",
        pattern: "(['\"])(.*?)\\1",
        engine: "Python re",
        url: "https://github.com/agenticdevelopmentstudio/agenticdevelopertoolkit/blob/0c004fcde35578f8579773a171c78f81784b691e/tools/check_doc_subpaths.py#L70",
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
            "regex parse error:\n    (['\"])(.*?)\\1\n               ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 2533usize,
        id: "41352c41f40975b0",
        pattern: "([^a-zA-Z0-9])\\1{3,}",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bertweet/tokenization_bertweet.py#L520",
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
            "regex parse error:\n    ([^a-zA-Z0-9])\\1{3,}\n                  ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 15449usize,
        id: "7c04a2f180b701e4",
        pattern: "([uU]?[rR]?)(\"\"\"|\"|\\'\\'\\'|\\')((\\\\.|.)*?)\\2",
        engine: "Python re",
        url: "https://github.com/GaoFCoding/AmadeusUI/blob/3d5a5c7e13ecc9d5df5fbe6f77569e1d3c8e6eee/renpy/python.py#L741",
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
            "regex parse error:\n    ([uU]?[rR]?)(\"\"\"|\"|\\'\\'\\'|\\')((\\\\.|.)*?)\\2\n                                            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2866usize,
        id: "8ef2520c8aae5679",
        pattern: "(\\w+)\\s*=\\s*([\\'\"])(.*?)\\2",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L26",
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
            "regex parse error:\n    (\\w+)\\s*=\\s*([\\'\"])(.*?)\\2\n                            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 4398usize,
        id: "f930c67520d1db59",
        pattern: "<iframe[^>]+src=([\"\\'])((?:https?:)?//players\\.brightcove\\.net/\\d+/[^/]+/index\\.html.+?)\\1",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L794",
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
            "regex parse error:\n    <iframe[^>]+src=([\"\\'])((?:https?:)?//players\\.brightcove\\.net/\\d+/[^/]+/index\\.html.+?)\\1\n                                                                                            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 4399usize,
        id: "ec864190f4226a23",
        pattern: "<iframe[^>]+src=([\\'\"])((?:https?:)?//link\\.brightcove\\.com/services/player/(?!\\1).+)\\1",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L433",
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
            "regex parse error:\n    <iframe[^>]+src=([\\'\"])((?:https?:)?//link\\.brightcove\\.com/services/player/(?!\\1).+)\\1\n                                                                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 5510usize,
        id: "bda5557a5cf9fae3",
        pattern: "[0-9a-f]{2}([-:])[0-9a-f]{2}(\\1[0-9a-f]{2}){4}$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/common/network.py#L165",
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
            "regex parse error:\n    [0-9a-f]{2}([-:])[0-9a-f]{2}(\\1[0-9a-f]{2}){4}$\n                                 ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 15058usize,
        id: "5b2bae2d361c6352",
        pattern: "\\s*,?\\s*url\\((?P<quote>\"|\\'|)[^\"\\'()]*(?P=quote)\\)[ ]*(?P<scale>[0-9.]*x)",
        engine: "Python re",
        url: "https://github.com/chromium/chromium/blob/a413695c9e8775c699e00b9011396c77c272419b/tools/grit/grit/gather/chrome_html.py#L50",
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
            "regex parse error:\n    \\s*,?\\s*url\\((?P<quote>\"|\\'|)[^\"\\'()]*(?P=quote)\\)[ ]*(?P<scale>[0-9.]*x)\n                                            ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 9617usize,
        id: "a90581644243f47c",
        pattern: "^([\"\\'`])(.+)\\1$|^\\[(.+)\\]$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2929",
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
            "regex parse error:\n    ^([\"\\'`])(.+)\\1$|^\\[(.+)\\]$\n                 ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 9810usize,
        id: "d49157e5268fafae",
        pattern: "^([^\\s=]+)\\s*=\\s*(?:(['\\\"])(.*?)\\2|(\\S*))$",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/client_reqrep.py#L85",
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
            "regex parse error:\n    ^([^\\s=]+)\\s*=\\s*(?:(['\\\"])(.*?)\\2|(\\S*))$\n                                    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 15032usize,
        id: "c280da7db80f57a0",
        pattern: "^(\\'|\")(?P<fname>.*?)\\1$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L129",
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
            "regex parse error:\n    ^(\\'|\")(?P<fname>.*?)\\1$\n                         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 13180usize,
        id: "5587f71151777135",
        pattern: "data-playable=([\"\\'])({.+?})\\1",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bbc.py#L978",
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
            "regex parse error:\n    data-playable=([\"\\'])({.+?})\\1\n                          ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 13276usize,
        id: "f63243851ad5a836",
        pattern: "file\\s*=\\s*([\"\\'])(.+?)\\1",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/canalc2.py#L36",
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
            "regex parse error:\n    file\\s*=\\s*([\"\\'])(.+?)\\1\n                           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_ac137b756a263b3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC137B756A263B3B,
        GROUP_NAME,
        "count_python_1_2_ac137b756a263b3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac137b756a263b3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac137b756a263b3b)]
    fn native_ac137b756a263b3b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac137b756a263b3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c44fdb11b70b9539(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C44FDB11B70B9539,
        GROUP_NAME,
        "count_python_x_meta_s_property_c44fdb11b70b9539"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::space_run(args = (8usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::alternating(args = (10usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c44fdb11b70b9539)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c44fdb11b70b9539)]
    fn native_c44fdb11b70b9539(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c44fdb11b70b9539"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa3e990cf7c89033(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA3E990CF7C89033,
        GROUP_NAME,
        "count_python_x_p_location_p_fa3e990cf7c89033"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa3e990cf7c89033)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa3e990cf7c89033)]
    fn native_fa3e990cf7c89033(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa3e990cf7c89033"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97f8d74802df6de8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97F8D74802DF6DE8,
        GROUP_NAME,
        "count_python_is_span_li_ul_97f8d74802df6de8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::space_run(args = (8usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::alternating(args = (10usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97f8d74802df6de8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97f8d74802df6de8)]
    fn native_97f8d74802df6de8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97f8d74802df6de8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0663dff63139e37c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0663DFF63139E37C,
        GROUP_NAME,
        "count_python_is_span_s_class_0663dff63139e37c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0663dff63139e37c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0663dff63139e37c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0663dff63139e37c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0663dff63139e37c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0663dff63139e37c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0663dff63139e37c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0663dff63139e37c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0663dff63139e37c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0663dff63139e37c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0663dff63139e37c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0663dff63139e37c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0663dff63139e37c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0663dff63139e37c)]
    fn native_0663dff63139e37c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0663dff63139e37c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fb5fc5e78c5a7d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FB5FC5E78C5A7D7,
        GROUP_NAME,
        "count_python_p_attribute_content_backgrou_8fb5fc5e78c5a7d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fb5fc5e78c5a7d7)]
    fn native_8fb5fc5e78c5a7d7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fb5fc5e78c5a7d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f2d7916ddbba422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5F2D7916DDBBA422, GROUP_NAME, "count_python_1_5f2d7916ddbba422")]
    #[bench::empty(args = (0usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f2d7916ddbba422)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f2d7916ddbba422)]
    fn native_5f2d7916ddbba422(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f2d7916ddbba422"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41352c41f40975b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41352C41F40975B0,
        GROUP_NAME,
        "count_python_a_za_z0_9_41352c41f40975b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41352c41f40975b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41352c41f40975b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41352c41f40975b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41352c41f40975b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41352c41f40975b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41352c41f40975b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41352c41f40975b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41352c41f40975b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_41352c41f40975b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41352c41f40975b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_41352c41f40975b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41352c41f40975b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41352c41f40975b0)]
    fn native_41352c41f40975b0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41352c41f40975b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c04a2f180b701e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C04A2F180B701E4,
        GROUP_NAME,
        "count_python_uu_rr_2_7c04a2f180b701e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c04a2f180b701e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c04a2f180b701e4)]
    fn native_7c04a2f180b701e4(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c04a2f180b701e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ef2520c8aae5679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EF2520C8AAE5679,
        GROUP_NAME,
        "count_python_w_s_s_2_8ef2520c8aae5679"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ef2520c8aae5679)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ef2520c8aae5679)]
    fn native_8ef2520c8aae5679(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ef2520c8aae5679"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f930c67520d1db59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F930C67520D1DB59,
        GROUP_NAME,
        "count_python_iframe_src_https_players_f930c67520d1db59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f930c67520d1db59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f930c67520d1db59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f930c67520d1db59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f930c67520d1db59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f930c67520d1db59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f930c67520d1db59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f930c67520d1db59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f930c67520d1db59)]
    #[bench::space_run(args = (8usize), setup = setup_native_f930c67520d1db59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f930c67520d1db59)]
    #[bench::alternating(args = (10usize), setup = setup_native_f930c67520d1db59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f930c67520d1db59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f930c67520d1db59)]
    fn native_f930c67520d1db59(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f930c67520d1db59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec864190f4226a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC864190F4226A23,
        GROUP_NAME,
        "count_python_iframe_src_https_link_ec864190f4226a23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec864190f4226a23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec864190f4226a23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec864190f4226a23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec864190f4226a23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec864190f4226a23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec864190f4226a23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec864190f4226a23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec864190f4226a23)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec864190f4226a23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec864190f4226a23)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec864190f4226a23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec864190f4226a23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec864190f4226a23)]
    fn native_ec864190f4226a23(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec864190f4226a23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bda5557a5cf9fae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDA5557A5CF9FAE3,
        GROUP_NAME,
        "count_python_0_9a_f_2_bda5557a5cf9fae3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::space_run(args = (8usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::alternating(args = (10usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bda5557a5cf9fae3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bda5557a5cf9fae3)]
    fn native_bda5557a5cf9fae3(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bda5557a5cf9fae3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b2bae2d361c6352(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B2BAE2D361C6352,
        GROUP_NAME,
        "count_python_s_s_url_p_5b2bae2d361c6352"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b2bae2d361c6352)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b2bae2d361c6352)]
    fn native_5b2bae2d361c6352(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b2bae2d361c6352"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a90581644243f47c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A90581644243F47C, GROUP_NAME, "count_python_1_a90581644243f47c")]
    #[bench::empty(args = (0usize), setup = setup_native_a90581644243f47c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a90581644243f47c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a90581644243f47c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a90581644243f47c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a90581644243f47c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a90581644243f47c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a90581644243f47c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a90581644243f47c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a90581644243f47c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a90581644243f47c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a90581644243f47c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a90581644243f47c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a90581644243f47c)]
    fn native_a90581644243f47c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a90581644243f47c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d49157e5268fafae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D49157E5268FAFAE,
        GROUP_NAME,
        "count_python_s_s_s_2_d49157e5268fafae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d49157e5268fafae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d49157e5268fafae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d49157e5268fafae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d49157e5268fafae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d49157e5268fafae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d49157e5268fafae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d49157e5268fafae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d49157e5268fafae)]
    #[bench::space_run(args = (8usize), setup = setup_native_d49157e5268fafae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d49157e5268fafae)]
    #[bench::alternating(args = (10usize), setup = setup_native_d49157e5268fafae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d49157e5268fafae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d49157e5268fafae)]
    fn native_d49157e5268fafae(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d49157e5268fafae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c280da7db80f57a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C280DA7DB80F57A0,
        GROUP_NAME,
        "count_python_p_fname_1_c280da7db80f57a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c280da7db80f57a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c280da7db80f57a0)]
    fn native_c280da7db80f57a0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c280da7db80f57a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5587f71151777135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5587F71151777135,
        GROUP_NAME,
        "count_python_data_playable_1_5587f71151777135"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5587f71151777135)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5587f71151777135)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5587f71151777135)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5587f71151777135)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5587f71151777135)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5587f71151777135)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5587f71151777135)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5587f71151777135)]
    #[bench::space_run(args = (8usize), setup = setup_native_5587f71151777135)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5587f71151777135)]
    #[bench::alternating(args = (10usize), setup = setup_native_5587f71151777135)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5587f71151777135)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5587f71151777135)]
    fn native_5587f71151777135(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5587f71151777135"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f63243851ad5a836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F63243851AD5A836,
        GROUP_NAME,
        "count_python_file_s_s_1_f63243851ad5a836"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f63243851ad5a836)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f63243851ad5a836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f63243851ad5a836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f63243851ad5a836)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f63243851ad5a836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f63243851ad5a836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f63243851ad5a836)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f63243851ad5a836)]
    #[bench::space_run(args = (8usize), setup = setup_native_f63243851ad5a836)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f63243851ad5a836)]
    #[bench::alternating(args = (10usize), setup = setup_native_f63243851ad5a836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f63243851ad5a836)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f63243851ad5a836)]
    fn native_f63243851ad5a836(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f63243851ad5a836"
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
                criterion::BenchmarkId::new(NATIVE_AC137B756A263B3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac137b756a263b3b(regime);
                    bencher.iter(|| native_ac137b756a263b3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C44FDB11B70B9539.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c44fdb11b70b9539(regime);
                    bencher.iter(|| native_c44fdb11b70b9539(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA3E990CF7C89033.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa3e990cf7c89033(regime);
                    bencher.iter(|| native_fa3e990cf7c89033(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97F8D74802DF6DE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97f8d74802df6de8(regime);
                    bencher.iter(|| native_97f8d74802df6de8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0663DFF63139E37C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0663dff63139e37c(regime);
                    bencher.iter(|| native_0663dff63139e37c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FB5FC5E78C5A7D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fb5fc5e78c5a7d7(regime);
                    bencher.iter(|| native_8fb5fc5e78c5a7d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F2D7916DDBBA422.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f2d7916ddbba422(regime);
                    bencher.iter(|| native_5f2d7916ddbba422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41352C41F40975B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41352c41f40975b0(regime);
                    bencher.iter(|| native_41352c41f40975b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C04A2F180B701E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c04a2f180b701e4(regime);
                    bencher.iter(|| native_7c04a2f180b701e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EF2520C8AAE5679.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ef2520c8aae5679(regime);
                    bencher.iter(|| native_8ef2520c8aae5679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F930C67520D1DB59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f930c67520d1db59(regime);
                    bencher.iter(|| native_f930c67520d1db59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC864190F4226A23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec864190f4226a23(regime);
                    bencher.iter(|| native_ec864190f4226a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDA5557A5CF9FAE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bda5557a5cf9fae3(regime);
                    bencher.iter(|| native_bda5557a5cf9fae3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B2BAE2D361C6352.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b2bae2d361c6352(regime);
                    bencher.iter(|| native_5b2bae2d361c6352(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A90581644243F47C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a90581644243f47c(regime);
                    bencher.iter(|| native_a90581644243f47c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D49157E5268FAFAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d49157e5268fafae(regime);
                    bencher.iter(|| native_d49157e5268fafae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C280DA7DB80F57A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c280da7db80f57a0(regime);
                    bencher.iter(|| native_c280da7db80f57a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5587F71151777135.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5587f71151777135(regime);
                    bencher.iter(|| native_5587f71151777135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F63243851AD5A836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f63243851ad5a836(regime);
                    bencher.iter(|| native_f63243851ad5a836(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AC137B756A263B3B , NATIVE_C44FDB11B70B9539 , NATIVE_FA3E990CF7C89033 , NATIVE_97F8D74802DF6DE8 , NATIVE_0663DFF63139E37C , NATIVE_8FB5FC5E78C5A7D7 , NATIVE_5F2D7916DDBBA422 , NATIVE_41352C41F40975B0 , NATIVE_7C04A2F180B701E4 , NATIVE_8EF2520C8AAE5679 , NATIVE_F930C67520D1DB59 , NATIVE_EC864190F4226A23 , NATIVE_BDA5557A5CF9FAE3 , NATIVE_5B2BAE2D361C6352 , NATIVE_A90581644243F47C , NATIVE_D49157E5268FAFAE , NATIVE_C280DA7DB80F57A0 , NATIVE_5587F71151777135 , NATIVE_F63243851AD5A836] , } , } ,);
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
