//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_foreign_syntax_000";
regexity::regex!(
    Native0,
    "\n        \\\\ (\n        [\\\\'\"abfnrtv]  # Standard C escape sequence\n        | [0-7]{1,3}   # Character with octal value\n        | x..          # Character with hex value\n        | N{[^}]+}     # Character name in the Unicode database\n        | u....        # Character with 16-bit hex value\n        | U........    # Character with 32-bit hex value\n        )\n        ",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\n    (?P<hostname>\n        [a-z0-9.-]+  # domain or ipv4\n    |\n        \\[[a-f0-9]*:[a-f0-9.:]+]  # ipv6\n    )\n    (?::(?P<port>[1-9][0-9]{,4}))?  # optional port\n    ",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\n    [ \\t]*  # ignore leading space\n    ([^ \\t=\";]+)  # key\n    (?:[ \\t]*=[ \\t]*  # optional =value, ignoring invalid space\n        (\n            \"(?:[^\\\\\"]|\\\\.)*\"  # quoted value with backslash escapes\n        |\n            [^ \\t\";]*  # token value\n        )\n    )?\n    [ \\t]*  # ignore trailing space\n    (?:;|\\Z)  # only if followed by semicolon or end\n    ",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "\n    [ \\t]*  # ignore leading space\n    ([Ww]/)?  # optional weak marker\n    \"([^\"]*)\"  # quoted value\n    [ \\t]*  # ignore trailing space\n    (?:,|\\Z)  # only if followed by comma or end\n    ",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\n    [^[\\](){}#'\"\\\\]+\n", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\n    \\s*                            # Optional whitespace at start of cookie\n    (?P<key>                       # Start of group 'key'\n    # aiohttp has extended to include [] for compatibility with real-world cookies\n    [\\w\\d!#%&'~_`><@,:/\\$\\*\\+\\-\\.\\^\\|\\)\\(\\?\\}\\{\\[\\]]+   # Any word of at least one letter\n    )                              # End of group 'key'\n    (                              # Optional group: there may not be a value.\n    \\s*=\\s*                          # Equal Sign\n    (?P<val>                         # Start of group 'val'\n    \"(?:[^\\\\\"]|\\\\.)*\"                  # Any double-quoted string (properly closed)\n    |                                  # or\n    \"[^\";]*                            # Unmatched opening quote (differs from SimpleCookie - issue #7993)\n    |                                  # or\n    # Special case for \"expires\" attr - RFC 822, RFC 850, RFC 1036, RFC 1123\n    (\\w{3,6}day|\\w{3}),\\s              # Day of the week or abbreviated day (with comma)\n    [\\w\\d\\s-]{9,11}\\s[\\d:]{8}\\s        # Date and time in specific format\n    (GMT|[+-]\\d{4})                     # Timezone: GMT or RFC 2822 offset like -0000, +0100\n                                        # NOTE: RFC 2822 timezone support is an aiohttp extension\n                                        # for issue #4493 - SimpleCookie does NOT support this\n    |                                  # or\n    # ANSI C asctime() format: \"Wed Jun  9 10:18:14 2021\"\n    # NOTE: This is an aiohttp extension for issue #4327 - SimpleCookie does NOT support this format\n    \\w{3}\\s+\\w{3}\\s+[\\s\\d]\\d\\s+\\d{2}:\\d{2}:\\d{2}\\s+\\d{4}\n    |                                  # or\n    [\\w\\d!#%&'~_`><@,:/\\$\\*\\+\\-\\.\\^\\|\\)\\(\\?\\}\\{\\=\\[\\]]*      # Any word or empty string\n    )                                # End of group 'val'\n    )?                             # End of optional value group\n    \\s*                            # Any number of spaces.\n    (\\s+|;|$)                      # Ending either at space, semicolon, or EOS.\n    ",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "((\\\\*)\\[([a-z#/@][^[]*?)])", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?:,(?P<attributes>[\\w(),]+))?(::)?(?P<name>\\b[a-z$_][\\w$]*\\b)(?:\\((?P<params>[\\w,]*)\\))?\\Z",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?:[^.[\\]]+\\.)+((?:[^.[\\]]+))",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?P<line>.*)&\\s*\\Z", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "([\\][,])", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "([\\w.:,]|-\\d|(?P<dict>{([\\w.:,]|-\\d)+}))+=?",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(\\(1054, \"Unknown column 'inf(e0)?' in 'field list'\"\\))(?#\n            )|inf can not be used with MySQL",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(\\\\*)(\\[[a-z#/@][^[]*?])", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(\\\\\\\\|\\\\{|\\\\}|{|})", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(\\d|\\\\frac{\\d+}{\\d+})", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "({%.*?%}|{{.*?}}|{#.*?#})", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "==={{(\\w+ \\w+)\\|el}}===", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "==={{(\\w+)\\|el}}===", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "[\"\\'\\\\\\s%,\\000-\\031]", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "[\\041-\\176]+:$", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "[][\\\\()<>@,:;\".]", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "[^\\041\\043-\\133\\135-\\176]", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "[^_]+(_[^_]+)+?\\Z", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "[0-9a-f]{64}\\Z", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "[0-9]{4}_(?:expand|migrate|contract)__[a-z0-9_]+\\.sql\\Z",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "\\${.*?}\\$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\.({.+?})\\.?", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\A(.+)\\s*(@__f2py_PARENTHESIS_(ROUND|SQUARE)_\\d+@)\\Z",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "\\A(.+)\\s*([=][=]|[!][=]|[<][=]|[<]|[>][=]|[>])\\s*(.+)\\Z",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "\\A(.+)\\s*[.](eq|ne|lt|le|gt|ge)[.]\\s*(.+)\\Z",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "\\A(?P<name>\\w+)\\s*\\(.*?\\)\\s*\\Z",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 33usize,
        id: "e856354b67581092",
        pattern: "\n        \\\\ (\n        [\\\\'\"abfnrtv]  # Standard C escape sequence\n        | [0-7]{1,3}   # Character with octal value\n        | x..          # Character with hex value\n        | N{[^}]+}     # Character name in the Unicode database\n        | u....        # Character with 16-bit hex value\n        | U........    # Character with 32-bit hex value\n        )\n        ",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/types.py#L112",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:         \\\\ (\n 3:         [\\\\'\"abfnrtv]  # Standard C escape sequence\n 4:         | [0-7]{1,3}   # Character with octal value\n 5:         | x..          # Character with hex value\n 6:         | N{[^}]+}     # Character name in the Unicode database\n                ^\n 7:         | u....        # Character with 16-bit hex value\n 8:         | U........    # Character with 32-bit hex value\n 9:         )\n10:         \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 44usize,
        id: "5e91697587ad4e71",
        pattern: "\n    (?P<hostname>\n        [a-z0-9.-]+  # domain or ipv4\n    |\n        \\[[a-f0-9]*:[a-f0-9.:]+]  # ipv6\n    )\n    (?::(?P<port>[1-9][0-9]{,4}))?  # optional port\n    ",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/sansio/utils.py#L12",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:     (?P<hostname>\n3:         [a-z0-9.-]+  # domain or ipv4\n4:     |\n5:         \\[[a-f0-9]*:[a-f0-9.:]+]  # ipv6\n6:     )\n7:     (?::(?P<port>[1-9][0-9]{,4}))?  # optional port\n                               ^\n8:     \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 51usize,
        id: "f3655719221c7218",
        pattern: "\n    [ \\t]*  # ignore leading space\n    ([^ \\t=\";]+)  # key\n    (?:[ \\t]*=[ \\t]*  # optional =value, ignoring invalid space\n        (\n            \"(?:[^\\\\\"]|\\\\.)*\"  # quoted value with backslash escapes\n        |\n            [^ \\t\";]*  # token value\n        )\n    )?\n    [ \\t]*  # ignore trailing space\n    (?:;|\\Z)  # only if followed by semicolon or end\n    ",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/sansio/http.py#L92",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:     [ \\t]*  # ignore leading space\n 3:     ([^ \\t=\";]+)  # key\n 4:     (?:[ \\t]*=[ \\t]*  # optional =value, ignoring invalid space\n 5:         (\n 6:             \"(?:[^\\\\\"]|\\\\.)*\"  # quoted value with backslash escapes\n 7:         |\n 8:             [^ \\t\";]*  # token value\n 9:         )\n10:     )?\n11:     [ \\t]*  # ignore trailing space\n12:     (?:;|\\Z)  # only if followed by semicolon or end\n             ^^\n13:     \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 50usize,
        id: "5b9086aa99e25ad0",
        pattern: "\n    [ \\t]*  # ignore leading space\n    ([Ww]/)?  # optional weak marker\n    \"([^\"]*)\"  # quoted value\n    [ \\t]*  # ignore trailing space\n    (?:,|\\Z)  # only if followed by comma or end\n    ",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/datastructures/etag.py#L11",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:     [ \\t]*  # ignore leading space\n3:     ([Ww]/)?  # optional weak marker\n4:     \"([^\"]*)\"  # quoted value\n5:     [ \\t]*  # ignore trailing space\n6:     (?:,|\\Z)  # only if followed by comma or end\n            ^^\n7:     \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 53usize,
        id: "0b3ff51815052fc7",
        pattern: "\n    [^[\\](){}#'\"\\\\]+\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/pyparse.py#L97",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:     [^[\\](){}#'\"\\\\]+\n       ^^\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 61usize,
        id: "10aef70c746c125a",
        pattern: "\n    \\s*                            # Optional whitespace at start of cookie\n    (?P<key>                       # Start of group 'key'\n    # aiohttp has extended to include [] for compatibility with real-world cookies\n    [\\w\\d!#%&'~_`><@,:/\\$\\*\\+\\-\\.\\^\\|\\)\\(\\?\\}\\{\\[\\]]+   # Any word of at least one letter\n    )                              # End of group 'key'\n    (                              # Optional group: there may not be a value.\n    \\s*=\\s*                          # Equal Sign\n    (?P<val>                         # Start of group 'val'\n    \"(?:[^\\\\\"]|\\\\.)*\"                  # Any double-quoted string (properly closed)\n    |                                  # or\n    \"[^\";]*                            # Unmatched opening quote (differs from SimpleCookie - issue #7993)\n    |                                  # or\n    # Special case for \"expires\" attr - RFC 822, RFC 850, RFC 1036, RFC 1123\n    (\\w{3,6}day|\\w{3}),\\s              # Day of the week or abbreviated day (with comma)\n    [\\w\\d\\s-]{9,11}\\s[\\d:]{8}\\s        # Date and time in specific format\n    (GMT|[+-]\\d{4})                     # Timezone: GMT or RFC 2822 offset like -0000, +0100\n                                        # NOTE: RFC 2822 timezone support is an aiohttp extension\n                                        # for issue #4493 - SimpleCookie does NOT support this\n    |                                  # or\n    # ANSI C asctime() format: \"Wed Jun  9 10:18:14 2021\"\n    # NOTE: This is an aiohttp extension for issue #4327 - SimpleCookie does NOT support this format\n    \\w{3}\\s+\\w{3}\\s+[\\s\\d]\\d\\s+\\d{2}:\\d{2}:\\d{2}\\s+\\d{4}\n    |                                  # or\n    [\\w\\d!#%&'~_`><@,:/\\$\\*\\+\\-\\.\\^\\|\\)\\(\\?\\}\\{\\=\\[\\]]*      # Any word or empty string\n    )                                # End of group 'val'\n    )?                             # End of optional value group\n    \\s*                            # Any number of spaces.\n    (\\s+|;|$)                      # Ending either at space, semicolon, or EOS.\n    ",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/_cookie_helpers.py#L50",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:     \\s*                            # Optional whitespace at start of cookie\n 3:     (?P<key>                       # Start of group 'key'\n 4:     # aiohttp has extended to include [] for compatibility with real-world cookies\n                                          ^^\n 5:     [\\w\\d!#%&'~_`><@,:/\\$\\*\\+\\-\\.\\^\\|\\)\\(\\?\\}\\{\\[\\]]+   # Any word of at least one letter\n 6:     )                              # End of group 'key'\n 7:     (                              # Optional group: there may not be a value.\n 8:     \\s*=\\s*                          # Equal Sign\n 9:     (?P<val>                         # Start of group 'val'\n10:     \"(?:[^\\\\\"]|\\\\.)*\"                  # Any double-quoted string (properly closed)\n11:     |                                  # or\n12:     \"[^\";]*                            # Unmatched opening quote (differs from SimpleCookie - issue #7993)\n13:     |                                  # or\n14:     # Special case for \"expires\" attr - RFC 822, RFC 850, RFC 1036, RFC 1123\n15:     (\\w{3,6}day|\\w{3}),\\s              # Day of the week or abbreviated day (with comma)\n16:     [\\w\\d\\s-]{9,11}\\s[\\d:]{8}\\s        # Date and time in specific format\n17:     (GMT|[+-]\\d{4})                     # Timezone: GMT or RFC 2822 offset like -0000, +0100\n18:                                         # NOTE: RFC 2822 timezone support is an aiohttp extension\n19:                                         # for issue #4493 - SimpleCookie does NOT support this\n20:     |                                  # or\n21:     # ANSI C asctime() format: \"Wed Jun  9 10:18:14 2021\"\n22:     # NOTE: This is an aiohttp extension for issue #4327 - SimpleCookie does NOT support this format\n23:     \\w{3}\\s+\\w{3}\\s+[\\s\\d]\\d\\s+\\d{2}:\\d{2}:\\d{2}\\s+\\d{4}\n24:     |                                  # or\n25:     [\\w\\d!#%&'~_`><@,:/\\$\\*\\+\\-\\.\\^\\|\\)\\(\\?\\}\\{\\=\\[\\]]*      # Any word or empty string\n26:     )                                # End of group 'val'\n27:     )?                             # End of optional value group\n28:     \\s*                            # Any number of spaces.\n29:     (\\s+|;|$)                      # Ending either at space, semicolon, or EOS.\n30:     \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 594usize,
        id: "7669fa4a4b9e7504",
        pattern: "((\\\\*)\\[([a-z#/@][^[]*?)])",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/markup.py#L12",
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
            "regex parse error:\n    ((\\\\*)\\[([a-z#/@][^[]*?)])\n                     ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 868usize,
        id: "d8ca6963d79a4180",
        pattern: "(?:,(?P<attributes>[\\w(),]+))?(::)?(?P<name>\\b[a-z$_][\\w$]*\\b)(?:\\((?P<params>[\\w,]*)\\))?\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L928",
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
            "regex parse error:\n    (?:,(?P<attributes>[\\w(),]+))?(::)?(?P<name>\\b[a-z$_][\\w$]*\\b)(?:\\((?P<params>[\\w,]*)\\))?\\Z\n                                                                                             ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 943usize,
        id: "3d1cec12d87f513b",
        pattern: "(?:[^.[\\]]+\\.)+((?:[^.[\\]]+))",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/json_schema.py#L2345",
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
            "regex parse error:\n    (?:[^.[\\]]+\\.)+((?:[^.[\\]]+))\n                       ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1399usize,
        id: "97acb1f248833426",
        pattern: "(?P<line>.*)&\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L381",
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
            "regex parse error:\n    (?P<line>.*)&\\s*\\Z\n                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 2408usize,
        id: "1818f1799454cafa",
        pattern: "([\\][,])",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/json_schema.py#L2340",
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
            "regex parse error:\n    ([\\][,])\n     ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 2443usize,
        id: "a2df8284eaff2053",
        pattern: "([\\w.:,]|-\\d|(?P<dict>{([\\w.:,]|-\\d)+}))+=?",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L3234",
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
            "regex parse error:\n    ([\\w.:,]|-\\d|(?P<dict>{([\\w.:,]|-\\d)+}))+=?\n                          ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 2594usize,
        id: "819dcff27be1d009",
        pattern: "(\\(1054, \"Unknown column 'inf(e0)?' in 'field list'\"\\))(?#\n            )|inf can not be used with MySQL",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/sql.py#L1623",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (\\(1054, \"Unknown column 'inf(e0)?' in 'field list'\"\\))(?#\n                                                            ^\n2:             )|inf can not be used with MySQL\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 2697usize,
        id: "179b813d12c8a4d9",
        pattern: "(\\\\*)(\\[[a-z#/@][^[]*?])",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/markup.py#L50",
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
            "regex parse error:\n    (\\\\*)(\\[[a-z#/@][^[]*?])\n                    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 2704usize,
        id: "33d73feb5f688712",
        pattern: "(\\\\\\\\|\\\\{|\\\\}|{|})",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/roles.py#L414",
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
            "regex parse error:\n    (\\\\\\\\|\\\\{|\\\\}|{|})\n             ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 2793usize,
        id: "621e164c26c3cae2",
        pattern: "(\\d|\\\\frac{\\d+}{\\d+})",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/printing/latex.py#L123",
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
            "regex parse error:\n    (\\d|\\\\frac{\\d+}{\\d+})\n               ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 3250usize,
        id: "954a4764bb7f8a67",
        pattern: "({%.*?%}|{{.*?}}|{#.*?#})",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/template/base.py#L93",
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
            "regex parse error:\n    ({%.*?%}|{{.*?}}|{#.*?#})\n     ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 4493usize,
        id: "b116356ba4d00949",
        pattern: "==={{(\\w+ \\w+)\\|el}}===",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/lang/el/get_pos_from_wiktionary.py#L7",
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
            "regex parse error:\n    ==={{(\\w+ \\w+)\\|el}}===\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 4494usize,
        id: "1a92de42fce33893",
        pattern: "==={{(\\w+)\\|el}}===",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/lang/el/get_pos_from_wiktionary.py#L6",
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
            "regex parse error:\n    ==={{(\\w+)\\|el}}===\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 5338usize,
        id: "ae6ae23eed86e76f",
        pattern: "[\"\\'\\\\\\s%,\\000-\\031]",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_arff.py#L166",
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
            "regex parse error:\n    [\"\\'\\\\\\s%,\\000-\\031]\n              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 5631usize,
        id: "c66b22ed9de84244",
        pattern: "[\\041-\\176]+:$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/header.py#L48",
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
            "regex parse error:\n    [\\041-\\176]+:$\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 5847usize,
        id: "d2c5fff7a9494e47",
        pattern: "[][\\\\()<>@,:;\".]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/utils.py#L43",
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
            "regex parse error:\n    [][\\\\()<>@,:;\".]\n    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 5968usize,
        id: "48822fc502c8beb7",
        pattern: "[^\\041\\043-\\133\\135-\\176]",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/helpers.py#L400",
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
            "regex parse error:\n    [^\\041\\043-\\133\\135-\\176]\n      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 6047usize,
        id: "f5aef009768a4111",
        pattern: "[^_]+(_[^_]+)+?\\Z",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L312",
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
            "regex parse error:\n    [^_]+(_[^_]+)+?\\Z\n                   ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 15155usize,
        id: "eefac1b743d74d9b",
        pattern: "[0-9a-f]{64}\\Z",
        engine: "Python re",
        url: "https://github.com/BillShiyaoZhang/desire-supply/blob/c276356ca1325c930ca773ea79fcccd570253aa2/platform/src/desire_platform/matching/adapters/postgres/migrations/catalog.py#L73",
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
            "regex parse error:\n    [0-9a-f]{64}\\Z\n                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 15154usize,
        id: "a0bffee6e929f675",
        pattern: "[0-9]{4}_(?:expand|migrate|contract)__[a-z0-9_]+\\.sql\\Z",
        engine: "Python re",
        url: "https://github.com/BillShiyaoZhang/desire-supply/blob/c276356ca1325c930ca773ea79fcccd570253aa2/platform/src/desire_platform/matching/adapters/postgres/migrations/catalog.py#L72",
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
            "regex parse error:\n    [0-9]{4}_(?:expand|migrate|contract)__[a-z0-9_]+\\.sql\\Z\n                                                         ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 15038usize,
        id: "8fedab92bf88b52e",
        pattern: "\\${.*?}\\$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L141",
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
            "regex parse error:\n    \\${.*?}\\$\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 6662usize,
        id: "4270a0f72fca8eb3",
        pattern: "\\.({.+?})\\.?",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L1333",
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
            "regex parse error:\n    \\.({.+?})\\.?\n       ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 6981usize,
        id: "d34ff073a7dcbcb9",
        pattern: "\\A(.+)\\s*(@__f2py_PARENTHESIS_(ROUND|SQUARE)_\\d+@)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1489",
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
            "regex parse error:\n    \\A(.+)\\s*(@__f2py_PARENTHESIS_(ROUND|SQUARE)_\\d+@)\\Z\n                                                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 6982usize,
        id: "9d1c27c90f47243f",
        pattern: "\\A(.+)\\s*([=][=]|[!][=]|[<][=]|[<]|[>][=]|[>])\\s*(.+)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1370",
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
            "regex parse error:\n    \\A(.+)\\s*([=][=]|[!][=]|[<][=]|[<]|[>][=]|[>])\\s*(.+)\\Z\n                                                         ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 6983usize,
        id: "305bcd0391d45f5c",
        pattern: "\\A(.+)\\s*[.](eq|ne|lt|le|gt|ge)[.]\\s*(.+)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1367",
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
            "regex parse error:\n    \\A(.+)\\s*[.](eq|ne|lt|le|gt|ge)[.]\\s*(.+)\\Z\n                                             ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 7023usize,
        id: "11862c274d293011",
        pattern: "\\A(?P<name>\\w+)\\s*\\(.*?\\)\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L3174",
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
            "regex parse error:\n    \\A(?P<name>\\w+)\\s*\\(.*?\\)\\s*\\Z\n                                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_e856354b67581092(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E856354B67581092,
        GROUP_NAME,
        "count_python_abfnrtv_standard_c_escape_e856354b67581092"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e856354b67581092)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e856354b67581092)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e856354b67581092)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e856354b67581092)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e856354b67581092)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e856354b67581092)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e856354b67581092)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e856354b67581092)]
    #[bench::space_run(args = (8usize), setup = setup_native_e856354b67581092)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e856354b67581092)]
    #[bench::alternating(args = (10usize), setup = setup_native_e856354b67581092)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e856354b67581092)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e856354b67581092)]
    fn native_e856354b67581092(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e856354b67581092"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e91697587ad4e71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E91697587AD4E71,
        GROUP_NAME,
        "count_python_p_hostname_a_z0_5e91697587ad4e71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e91697587ad4e71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e91697587ad4e71)]
    fn native_5e91697587ad4e71(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e91697587ad4e71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3655719221c7218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3655719221C7218,
        GROUP_NAME,
        "count_python_t_ignore_leading_space_f3655719221c7218"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3655719221c7218)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3655719221c7218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3655719221c7218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3655719221c7218)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3655719221c7218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3655719221c7218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3655719221c7218)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3655719221c7218)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3655719221c7218)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3655719221c7218)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3655719221c7218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3655719221c7218)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3655719221c7218)]
    fn native_f3655719221c7218(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3655719221c7218"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b9086aa99e25ad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B9086AA99E25AD0,
        GROUP_NAME,
        "count_python_t_ignore_leading_space_5b9086aa99e25ad0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b9086aa99e25ad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b9086aa99e25ad0)]
    fn native_5b9086aa99e25ad0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b9086aa99e25ad0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b3ff51815052fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B3FF51815052FC7,
        GROUP_NAME,
        "count_python_pattern_0b3ff51815052fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b3ff51815052fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b3ff51815052fc7)]
    fn native_0b3ff51815052fc7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b3ff51815052fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10aef70c746c125a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10AEF70C746C125A,
        GROUP_NAME,
        "count_python_s_optional_whitespace_at_10aef70c746c125a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10aef70c746c125a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10aef70c746c125a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10aef70c746c125a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10aef70c746c125a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10aef70c746c125a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10aef70c746c125a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10aef70c746c125a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10aef70c746c125a)]
    #[bench::space_run(args = (8usize), setup = setup_native_10aef70c746c125a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10aef70c746c125a)]
    #[bench::alternating(args = (10usize), setup = setup_native_10aef70c746c125a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10aef70c746c125a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10aef70c746c125a)]
    fn native_10aef70c746c125a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10aef70c746c125a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7669fa4a4b9e7504(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7669FA4A4B9E7504,
        GROUP_NAME,
        "count_python_a_z_7669fa4a4b9e7504"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::space_run(args = (8usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::alternating(args = (10usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7669fa4a4b9e7504)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7669fa4a4b9e7504)]
    fn native_7669fa4a4b9e7504(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7669fa4a4b9e7504"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8ca6963d79a4180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8CA6963D79A4180,
        GROUP_NAME,
        "count_python_p_attributes_w_p_d8ca6963d79a4180"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8ca6963d79a4180)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8ca6963d79a4180)]
    fn native_d8ca6963d79a4180(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8ca6963d79a4180"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d1cec12d87f513b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D1CEC12D87F513B,
        GROUP_NAME,
        "count_python_pattern_3d1cec12d87f513b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d1cec12d87f513b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d1cec12d87f513b)]
    fn native_3d1cec12d87f513b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d1cec12d87f513b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97acb1f248833426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97ACB1F248833426,
        GROUP_NAME,
        "count_python_p_line_s_z_97acb1f248833426"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97acb1f248833426)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97acb1f248833426)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97acb1f248833426)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97acb1f248833426)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97acb1f248833426)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97acb1f248833426)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97acb1f248833426)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97acb1f248833426)]
    #[bench::space_run(args = (8usize), setup = setup_native_97acb1f248833426)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97acb1f248833426)]
    #[bench::alternating(args = (10usize), setup = setup_native_97acb1f248833426)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97acb1f248833426)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97acb1f248833426)]
    fn native_97acb1f248833426(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97acb1f248833426"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1818f1799454cafa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1818F1799454CAFA,
        GROUP_NAME,
        "count_python_pattern_1818f1799454cafa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1818f1799454cafa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1818f1799454cafa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1818f1799454cafa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1818f1799454cafa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1818f1799454cafa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1818f1799454cafa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1818f1799454cafa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1818f1799454cafa)]
    #[bench::space_run(args = (8usize), setup = setup_native_1818f1799454cafa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1818f1799454cafa)]
    #[bench::alternating(args = (10usize), setup = setup_native_1818f1799454cafa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1818f1799454cafa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1818f1799454cafa)]
    fn native_1818f1799454cafa(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1818f1799454cafa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2df8284eaff2053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2DF8284EAFF2053,
        GROUP_NAME,
        "count_python_w_d_p_dict_a2df8284eaff2053"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2df8284eaff2053)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2df8284eaff2053)]
    fn native_a2df8284eaff2053(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2df8284eaff2053"
        );
        std::hint::black_box(result)
    }
    fn setup_native_819dcff27be1d009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_819DCFF27BE1D009,
        GROUP_NAME,
        "count_python_1054_unknown_column_inf_819dcff27be1d009"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_819dcff27be1d009)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_819dcff27be1d009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_819dcff27be1d009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_819dcff27be1d009)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_819dcff27be1d009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_819dcff27be1d009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_819dcff27be1d009)]
    #[bench::zero_run(args = (7usize), setup = setup_native_819dcff27be1d009)]
    #[bench::space_run(args = (8usize), setup = setup_native_819dcff27be1d009)]
    #[bench::newline_run(args = (9usize), setup = setup_native_819dcff27be1d009)]
    #[bench::alternating(args = (10usize), setup = setup_native_819dcff27be1d009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_819dcff27be1d009)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_819dcff27be1d009)]
    fn native_819dcff27be1d009(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_819dcff27be1d009"
        );
        std::hint::black_box(result)
    }
    fn setup_native_179b813d12c8a4d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_179B813D12C8A4D9,
        GROUP_NAME,
        "count_python_a_z_179b813d12c8a4d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_179b813d12c8a4d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_179b813d12c8a4d9)]
    fn native_179b813d12c8a4d9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_179b813d12c8a4d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33d73feb5f688712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33D73FEB5F688712,
        GROUP_NAME,
        "count_python_pattern_33d73feb5f688712"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33d73feb5f688712)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33d73feb5f688712)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33d73feb5f688712)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33d73feb5f688712)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33d73feb5f688712)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33d73feb5f688712)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33d73feb5f688712)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33d73feb5f688712)]
    #[bench::space_run(args = (8usize), setup = setup_native_33d73feb5f688712)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33d73feb5f688712)]
    #[bench::alternating(args = (10usize), setup = setup_native_33d73feb5f688712)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33d73feb5f688712)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33d73feb5f688712)]
    fn native_33d73feb5f688712(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33d73feb5f688712"
        );
        std::hint::black_box(result)
    }
    fn setup_native_621e164c26c3cae2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_621E164C26C3CAE2,
        GROUP_NAME,
        "count_python_d_frac_d_d_621e164c26c3cae2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::space_run(args = (8usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::alternating(args = (10usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_621e164c26c3cae2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_621e164c26c3cae2)]
    fn native_621e164c26c3cae2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_621e164c26c3cae2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_954a4764bb7f8a67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_954A4764BB7F8A67,
        GROUP_NAME,
        "count_python_pattern_954a4764bb7f8a67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::space_run(args = (8usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::alternating(args = (10usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_954a4764bb7f8a67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_954a4764bb7f8a67)]
    fn native_954a4764bb7f8a67(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_954a4764bb7f8a67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b116356ba4d00949(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B116356BA4D00949,
        GROUP_NAME,
        "count_python_w_w_el_b116356ba4d00949"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b116356ba4d00949)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b116356ba4d00949)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b116356ba4d00949)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b116356ba4d00949)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b116356ba4d00949)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b116356ba4d00949)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b116356ba4d00949)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b116356ba4d00949)]
    #[bench::space_run(args = (8usize), setup = setup_native_b116356ba4d00949)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b116356ba4d00949)]
    #[bench::alternating(args = (10usize), setup = setup_native_b116356ba4d00949)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b116356ba4d00949)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b116356ba4d00949)]
    fn native_b116356ba4d00949(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b116356ba4d00949"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a92de42fce33893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A92DE42FCE33893,
        GROUP_NAME,
        "count_python_w_el_1a92de42fce33893"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a92de42fce33893)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a92de42fce33893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a92de42fce33893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a92de42fce33893)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a92de42fce33893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a92de42fce33893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a92de42fce33893)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a92de42fce33893)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a92de42fce33893)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a92de42fce33893)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a92de42fce33893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a92de42fce33893)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a92de42fce33893)]
    fn native_1a92de42fce33893(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a92de42fce33893"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae6ae23eed86e76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE6AE23EED86E76F,
        GROUP_NAME,
        "count_python_s_000_031_ae6ae23eed86e76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae6ae23eed86e76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae6ae23eed86e76f)]
    fn native_ae6ae23eed86e76f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae6ae23eed86e76f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c66b22ed9de84244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C66B22ED9DE84244,
        GROUP_NAME,
        "count_python_041_176_c66b22ed9de84244"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::space_run(args = (8usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::alternating(args = (10usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c66b22ed9de84244)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c66b22ed9de84244)]
    fn native_c66b22ed9de84244(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c66b22ed9de84244"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2c5fff7a9494e47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2C5FFF7A9494E47,
        GROUP_NAME,
        "count_python_pattern_d2c5fff7a9494e47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2c5fff7a9494e47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2c5fff7a9494e47)]
    fn native_d2c5fff7a9494e47(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2c5fff7a9494e47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48822fc502c8beb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48822FC502C8BEB7,
        GROUP_NAME,
        "count_python_041_043_133_135_48822fc502c8beb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48822fc502c8beb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48822fc502c8beb7)]
    fn native_48822fc502c8beb7(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48822fc502c8beb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5aef009768a4111(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F5AEF009768A4111, GROUP_NAME, "count_python_z_f5aef009768a4111")]
    #[bench::empty(args = (0usize), setup = setup_native_f5aef009768a4111)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5aef009768a4111)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5aef009768a4111)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5aef009768a4111)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5aef009768a4111)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5aef009768a4111)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5aef009768a4111)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5aef009768a4111)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5aef009768a4111)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5aef009768a4111)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5aef009768a4111)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5aef009768a4111)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5aef009768a4111)]
    fn native_f5aef009768a4111(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5aef009768a4111"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eefac1b743d74d9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEFAC1B743D74D9B,
        GROUP_NAME,
        "count_python_0_9a_f_64_eefac1b743d74d9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eefac1b743d74d9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eefac1b743d74d9b)]
    fn native_eefac1b743d74d9b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eefac1b743d74d9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0bffee6e929f675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0BFFEE6E929F675,
        GROUP_NAME,
        "count_python_0_9_4_expand_a0bffee6e929f675"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0bffee6e929f675)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0bffee6e929f675)]
    fn native_a0bffee6e929f675(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0bffee6e929f675"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fedab92bf88b52e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FEDAB92BF88B52E,
        GROUP_NAME,
        "count_python_pattern_8fedab92bf88b52e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fedab92bf88b52e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fedab92bf88b52e)]
    fn native_8fedab92bf88b52e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fedab92bf88b52e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4270a0f72fca8eb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4270A0F72FCA8EB3,
        GROUP_NAME,
        "count_python_pattern_4270a0f72fca8eb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4270a0f72fca8eb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4270a0f72fca8eb3)]
    fn native_4270a0f72fca8eb3(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4270a0f72fca8eb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d34ff073a7dcbcb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D34FF073A7DCBCB9,
        GROUP_NAME,
        "count_python_a_s_f2py_parenthesis_d34ff073a7dcbcb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d34ff073a7dcbcb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d34ff073a7dcbcb9)]
    fn native_d34ff073a7dcbcb9(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d34ff073a7dcbcb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d1c27c90f47243f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D1C27C90F47243F,
        GROUP_NAME,
        "count_python_a_s_s_z_9d1c27c90f47243f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d1c27c90f47243f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d1c27c90f47243f)]
    fn native_9d1c27c90f47243f(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d1c27c90f47243f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_305bcd0391d45f5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_305BCD0391D45F5C,
        GROUP_NAME,
        "count_python_a_s_eq_ne_305bcd0391d45f5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_305bcd0391d45f5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_305bcd0391d45f5c)]
    fn native_305bcd0391d45f5c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_305bcd0391d45f5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11862c274d293011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11862C274D293011,
        GROUP_NAME,
        "count_python_a_p_name_w_11862c274d293011"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11862c274d293011)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11862c274d293011)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11862c274d293011)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11862c274d293011)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11862c274d293011)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11862c274d293011)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11862c274d293011)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11862c274d293011)]
    #[bench::space_run(args = (8usize), setup = setup_native_11862c274d293011)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11862c274d293011)]
    #[bench::alternating(args = (10usize), setup = setup_native_11862c274d293011)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11862c274d293011)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11862c274d293011)]
    fn native_11862c274d293011(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11862c274d293011"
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
                criterion::BenchmarkId::new(NATIVE_E856354B67581092.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e856354b67581092(regime);
                    bencher.iter(|| native_e856354b67581092(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E91697587AD4E71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e91697587ad4e71(regime);
                    bencher.iter(|| native_5e91697587ad4e71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3655719221C7218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3655719221c7218(regime);
                    bencher.iter(|| native_f3655719221c7218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B9086AA99E25AD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b9086aa99e25ad0(regime);
                    bencher.iter(|| native_5b9086aa99e25ad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B3FF51815052FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b3ff51815052fc7(regime);
                    bencher.iter(|| native_0b3ff51815052fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10AEF70C746C125A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10aef70c746c125a(regime);
                    bencher.iter(|| native_10aef70c746c125a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7669FA4A4B9E7504.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7669fa4a4b9e7504(regime);
                    bencher.iter(|| native_7669fa4a4b9e7504(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8CA6963D79A4180.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8ca6963d79a4180(regime);
                    bencher.iter(|| native_d8ca6963d79a4180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D1CEC12D87F513B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d1cec12d87f513b(regime);
                    bencher.iter(|| native_3d1cec12d87f513b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97ACB1F248833426.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97acb1f248833426(regime);
                    bencher.iter(|| native_97acb1f248833426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1818F1799454CAFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1818f1799454cafa(regime);
                    bencher.iter(|| native_1818f1799454cafa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2DF8284EAFF2053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2df8284eaff2053(regime);
                    bencher.iter(|| native_a2df8284eaff2053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_819DCFF27BE1D009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_819dcff27be1d009(regime);
                    bencher.iter(|| native_819dcff27be1d009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_179B813D12C8A4D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_179b813d12c8a4d9(regime);
                    bencher.iter(|| native_179b813d12c8a4d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33D73FEB5F688712.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33d73feb5f688712(regime);
                    bencher.iter(|| native_33d73feb5f688712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_621E164C26C3CAE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_621e164c26c3cae2(regime);
                    bencher.iter(|| native_621e164c26c3cae2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_954A4764BB7F8A67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_954a4764bb7f8a67(regime);
                    bencher.iter(|| native_954a4764bb7f8a67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B116356BA4D00949.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b116356ba4d00949(regime);
                    bencher.iter(|| native_b116356ba4d00949(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A92DE42FCE33893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a92de42fce33893(regime);
                    bencher.iter(|| native_1a92de42fce33893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE6AE23EED86E76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae6ae23eed86e76f(regime);
                    bencher.iter(|| native_ae6ae23eed86e76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C66B22ED9DE84244.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c66b22ed9de84244(regime);
                    bencher.iter(|| native_c66b22ed9de84244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2C5FFF7A9494E47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2c5fff7a9494e47(regime);
                    bencher.iter(|| native_d2c5fff7a9494e47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48822FC502C8BEB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48822fc502c8beb7(regime);
                    bencher.iter(|| native_48822fc502c8beb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5AEF009768A4111.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5aef009768a4111(regime);
                    bencher.iter(|| native_f5aef009768a4111(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEFAC1B743D74D9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eefac1b743d74d9b(regime);
                    bencher.iter(|| native_eefac1b743d74d9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0BFFEE6E929F675.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0bffee6e929f675(regime);
                    bencher.iter(|| native_a0bffee6e929f675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FEDAB92BF88B52E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fedab92bf88b52e(regime);
                    bencher.iter(|| native_8fedab92bf88b52e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4270A0F72FCA8EB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4270a0f72fca8eb3(regime);
                    bencher.iter(|| native_4270a0f72fca8eb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D34FF073A7DCBCB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d34ff073a7dcbcb9(regime);
                    bencher.iter(|| native_d34ff073a7dcbcb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D1C27C90F47243F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d1c27c90f47243f(regime);
                    bencher.iter(|| native_9d1c27c90f47243f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_305BCD0391D45F5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_305bcd0391d45f5c(regime);
                    bencher.iter(|| native_305bcd0391d45f5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11862C274D293011.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11862c274d293011(regime);
                    bencher.iter(|| native_11862c274d293011(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E856354B67581092 , NATIVE_5E91697587AD4E71 , NATIVE_F3655719221C7218 , NATIVE_5B9086AA99E25AD0 , NATIVE_0B3FF51815052FC7 , NATIVE_10AEF70C746C125A , NATIVE_7669FA4A4B9E7504 , NATIVE_D8CA6963D79A4180 , NATIVE_3D1CEC12D87F513B , NATIVE_97ACB1F248833426 , NATIVE_1818F1799454CAFA , NATIVE_A2DF8284EAFF2053 , NATIVE_819DCFF27BE1D009 , NATIVE_179B813D12C8A4D9 , NATIVE_33D73FEB5F688712 , NATIVE_621E164C26C3CAE2 , NATIVE_954A4764BB7F8A67 , NATIVE_B116356BA4D00949 , NATIVE_1A92DE42FCE33893 , NATIVE_AE6AE23EED86E76F , NATIVE_C66B22ED9DE84244 , NATIVE_D2C5FFF7A9494E47 , NATIVE_48822FC502C8BEB7 , NATIVE_F5AEF009768A4111 , NATIVE_EEFAC1B743D74D9B , NATIVE_A0BFFEE6E929F675 , NATIVE_8FEDAB92BF88B52E , NATIVE_4270A0F72FCA8EB3 , NATIVE_D34FF073A7DCBCB9 , NATIVE_9D1C27C90F47243F , NATIVE_305BCD0391D45F5C , NATIVE_11862C274D293011] , } , } ,);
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
