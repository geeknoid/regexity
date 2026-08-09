//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_lookbehind_000";
regexity::regex!(
    Native0,
    "\n                '.*?(?<!\\\\)' |    # single quoted strings or\n                \".*?(?<!\\\\)\" |    # double quoted strings or\n                \\w+          |    # identifier\n                \\S                # other characters\n                ",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\n                (?:\n                \\A|(?<=[^a-zA-Z])\n                )\n                Pi                  # 'Pi' is 3.14159... in Mathematica\n                (?=[^a-zA-Z])\n                ",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native4,
    "\n                (?:(?<=[a-zA-Z\\d])|(?<=\\d\\.))     # a letter or a number\n                \\s+                               # any number of whitespaces\n                (?:(?=[a-zA-Z\\d])|(?=\\.\\d))       # a letter or a number\n                ",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native6,
    "\n            (?:(?<!\\{)|^)\\{  # start of the string or a non-{ followed by a single {\n                ([^{].*?)  # contents of the brackets except if begins with {{\n            \\}(?:(?!\\})|$)  # A } followed by end of the string or a non-}\n            ",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "\n            (?<![A-Za-z0-9_])   # Negative lookbehind: ensure CHECK is not\n                                # part of an identifier (e.g., table name\n                                # like \"tableCHECK\")\n\n            (?:                 # Optional CONSTRAINT clause\n                CONSTRAINT\\s+\n                (               # Group 1: Constraint name (quoted or unquoted)\n                    \"(?:[^\"]|\"\")+\"        # Double-quoted: \"name\" or \"na\"\"me\"\n                    |'(?:[^']|'')+'  # Single-quoted: 'name' or 'na''me'\n                    |\\[(?:[^\\]]|\\]\\])+\\]  # Bracket-quoted: [name] or [na]]me]\n                    |`(?:[^`]|``)+`       # Backtick-quoted: `name` or `na``me`\n                    |\\S+                  # Unquoted: simple_name\n                )\n                \\s+\n            )?\n\n            CHECK\\s*\\(          # CHECK keyword followed by opening paren\n            ",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\n  (\n    (?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n   )\n  ([\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*        # value indicator\n    ('[^']*'                        # LITA-enclosed value\n    |\"[^\"]*\"                        # LIT-enclosed value\n    |(?!['\"])[^>\\t\\n\\r\\f ]*         # bare value\n    )\n   )?\n  (?:[\\t\\n\\r\\f ]|/(?!>))*           # possibly followed by a space\n",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "\n  <[a-zA-Z][^\\t\\n\\r\\f />\\x00]*       # tag name\n  (?:[\\s/]*                          # optional whitespace before attribute name\n    (?:(?<=['\"\\s/])[^\\s/>][^\\s/=>]*  # attribute name\n      (?:\\s*=+\\s*                    # value indicator\n        (?:'[^']*'                   # LITA-enclosed value\n          |\"[^\"]*\"                   # LIT-enclosed value\n          |(?!['\"])[^>\\s]*           # bare value\n         )\n        \\s*                          # possibly followed by a space\n       )?(?:\\s|/(?!>))*\n     )*\n   )?\n  \\s*                                # trailing whitespace\n",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\n  [a-zA-Z][^\\t\\n\\r\\f />]*           # tag name\n  [\\t\\n\\r\\f /]*                     # optional whitespace before attribute name\n  (?:(?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n    (?:[\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*    # value indicator\n      (?:'[^']*'                    # LITA-enclosed value\n        |\"[^\"]*\"                    # LIT-enclosed value\n        |(?!['\"])[^>\\t\\n\\r\\f ]*     # bare value\n       )\n     )?\n    [\\t\\n\\r\\f /]*                   # possibly followed by a space\n   )*\n   >?\n",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "((?::(?:[a-zA-Z0-9]+[\\-_+:.])*[a-zA-Z0-9]+:`.+?`)|(?:``.+?``)|(?::meta .+:.*)|(?:`.+?\\s*(?<!\\x00)<.*?>`))",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "((?:^|(?<!\\\\))(?:\\\\\\\\)*)(\\\\?)([?*+^$]|\\\\[bBAZ])",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "((?<!\\d[edED])[+-])", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(.*)(?<!\\\\)#\\s*noqa\\s*$", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(?!-)[a-z\\d-]{1,63}(?<!-)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(?!-)[a-z\\d-]{1,63}(?<!-)$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?!-)[a-z\\d\\*-]{1,63}(?<!-)", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(?<!&)&(?![&\\s])", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?<!:):(?!:)", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?<![:\\w\\$\\x5c]):([\\w\\$]+)(?![:\\w\\$])",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(?<![:\\w\\x5c]):(\\w+)(?!:)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?<![\\w!.])([\\d.]{3,})(?:,\\d+)?\\s*€(?!\\w)",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?<![\\w!.])(\\d+)\\s*(?:m²|mq|m2)\\b",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?<![\\w!.])(\\d+)\\s*local[ei]\\b",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?<![\\w!.])€\\s*([\\d.]{3,})(?:,\\d+)?",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?<![\\w\"\\[])'?\\[\\d+\\][^!\"\\[\\]]*'?!",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?<![\\w@!])@((?:sec|fig|tbl|eq|lst|algo?)-[A-Za-z0-9][\\w-]*)",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?<![A-Za-z0-9_!@#\\$%&*])@(([A-Za-z0-9_]){20}(?!@))|(?<![A-Za-z0-9_!@#\\$%&*])@(([A-Za-z0-9_]){1,19})(?![A-Za-z0-9_]*@)",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?<![A-Za-z0-9_])\\^\\{[^}\\n]{1,40}\\}",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?<![A-Za-z0-9_])_\\{[^}\\n]{1,40}\\}",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "(?<![A-Za-z])[A-Za-z]:[\\\\/]", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2usize,
        id: "3862638a46e33a76",
        pattern: "\n                '.*?(?<!\\\\)' |    # single quoted strings or\n                \".*?(?<!\\\\)\" |    # double quoted strings or\n                \\w+          |    # identifier\n                \\S                # other characters\n                ",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2938",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:                 '.*?(?<!\\\\)' |    # single quoted strings or\n                       ^^^^\n3:                 \".*?(?<!\\\\)\" |    # double quoted strings or\n4:                 \\w+          |    # identifier\n5:                 \\S                # other characters\n6:                 \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 3usize,
        id: "8abce141b71b1727",
        pattern: "\n                (?:\n                \\A|(?<=[^a-zA-Z])\n                )\n                Pi                  # 'Pi' is 3.14159... in Mathematica\n                (?=[^a-zA-Z])\n                ",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/mathematica.py#L308",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:                 (?:\n3:                 \\A|(?<=[^a-zA-Z])\n                      ^^^^\n4:                 )\n5:                 Pi                  # 'Pi' is 3.14159... in Mathematica\n6:                 (?=[^a-zA-Z])\n7:                 \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 4usize,
        id: "92df41e0e74142a0",
        pattern: "\n                (?:\n                \\A|(?<=[^a-zA-Z])   # at the top or a non-letter\n                )\n                [A-Z][a-zA-Z\\d]*    # Function\n                (?=\\[)              # [ as a character\n                ",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/mathematica.py#L319",
        dialect: "python",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 222: unterminated character class"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:                 (?:\n3:                 \\A|(?<=[^a-zA-Z])   # at the top or a non-letter\n                      ^^^^\n4:                 )\n5:                 [A-Z][a-zA-Z\\d]*    # Function\n6:                 (?=\\[)              # [ as a character\n7:                 \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 5usize,
        id: "fc575d89ffd5e172",
        pattern: "\n                (?:(?<=[])\\d])|(?<=\\d\\.))       # ], ) or a number\n                                                # ''\n                (?=[(a-zA-Z])                   # ( or a single letter\n                ",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/mathematica.py#L290",
        dialect: "python",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 54: unexpected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:                 (?:(?<=[])\\d])|(?<=\\d\\.))       # ], ) or a number\n                      ^^^^\n3:                                                 # ''\n4:                 (?=[(a-zA-Z])                   # ( or a single letter\n5:                 \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 6usize,
        id: "70944227cd59f506",
        pattern: "\n                (?:(?<=[a-zA-Z\\d])|(?<=\\d\\.))     # a letter or a number\n                \\s+                               # any number of whitespaces\n                (?:(?=[a-zA-Z\\d])|(?=\\.\\d))       # a letter or a number\n                ",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/mathematica.py#L281",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:                 (?:(?<=[a-zA-Z\\d])|(?<=\\d\\.))     # a letter or a number\n                      ^^^^\n3:                 \\s+                               # any number of whitespaces\n4:                 (?:(?=[a-zA-Z\\d])|(?=\\.\\d))       # a letter or a number\n5:                 \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 7usize,
        id: "d5280b08b881dd5f",
        pattern: "\n                (?<=[a-zA-Z])       # a letter\n                \\(                  # ( as a character\n                (?=.)               # any characters\n                ",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/mathematica.py#L299",
        dialect: "python",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 172: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:                 (?<=[a-zA-Z])       # a letter\n                   ^^^^\n3:                 \\(                  # ( as a character\n4:                 (?=.)               # any characters\n5:                 \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 20usize,
        id: "6baaaaabbd057929",
        pattern: "\n            (?:(?<!\\{)|^)\\{  # start of the string or a non-{ followed by a single {\n                ([^{].*?)  # contents of the brackets except if begins with {{\n            \\}(?:(?!\\})|$)  # A } followed by end of the string or a non-}\n            ",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/black/strings.py#L231",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2:             (?:(?<!\\{)|^)\\{  # start of the string or a non-{ followed by a single {\n                  ^^^^\n3:                 ([^{].*?)  # contents of the brackets except if begins with {{\n4:             \\}(?:(?!\\})|$)  # A } followed by end of the string or a non-}\n5:             \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 21usize,
        id: "4cb2e6e4232878a9",
        pattern: "\n            (?<![A-Za-z0-9_])   # Negative lookbehind: ensure CHECK is not\n                                # part of an identifier (e.g., table name\n                                # like \"tableCHECK\")\n\n            (?:                 # Optional CONSTRAINT clause\n                CONSTRAINT\\s+\n                (               # Group 1: Constraint name (quoted or unquoted)\n                    \"(?:[^\"]|\"\")+\"        # Double-quoted: \"name\" or \"na\"\"me\"\n                    |'(?:[^']|'')+'  # Single-quoted: 'name' or 'na''me'\n                    |\\[(?:[^\\]]|\\]\\])+\\]  # Bracket-quoted: [name] or [na]]me]\n                    |`(?:[^`]|``)+`       # Backtick-quoted: `name` or `na``me`\n                    |\\S+                  # Unquoted: simple_name\n                )\n                \\s+\n            )?\n\n            CHECK\\s*\\(          # CHECK keyword followed by opening paren\n            ",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2896",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:             (?<![A-Za-z0-9_])   # Negative lookbehind: ensure CHECK is not\n                ^^^^\n 3:                                 # part of an identifier (e.g., table name\n 4:                                 # like \"tableCHECK\")\n 5: \n 6:             (?:                 # Optional CONSTRAINT clause\n 7:                 CONSTRAINT\\s+\n 8:                 (               # Group 1: Constraint name (quoted or unquoted)\n 9:                     \"(?:[^\"]|\"\")+\"        # Double-quoted: \"name\" or \"na\"\"me\"\n10:                     |'(?:[^']|'')+'  # Single-quoted: 'name' or 'na''me'\n11:                     |\\[(?:[^\\]]|\\]\\])+\\]  # Bracket-quoted: [name] or [na]]me]\n12:                     |`(?:[^`]|``)+`       # Backtick-quoted: `name` or `na``me`\n13:                     |\\S+                  # Unquoted: simple_name\n14:                 )\n15:                 \\s+\n16:             )?\n17: \n18:             CHECK\\s*\\(          # CHECK keyword followed by opening paren\n19:             \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 64usize,
        id: "d998b9c4e27af6f9",
        pattern: "\n  (\n    (?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n   )\n  ([\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*        # value indicator\n    ('[^']*'                        # LITA-enclosed value\n    |\"[^\"]*\"                        # LIT-enclosed value\n    |(?!['\"])[^>\\t\\n\\r\\f ]*         # bare value\n    )\n   )?\n  (?:[\\t\\n\\r\\f ]|/(?!>))*           # possibly followed by a space\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L45",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:   (\n 3:     (?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n        ^^^^\n 4:    )\n 5:   ([\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*        # value indicator\n 6:     ('[^']*'                        # LITA-enclosed value\n 7:     |\"[^\"]*\"                        # LIT-enclosed value\n 8:     |(?!['\"])[^>\\t\\n\\r\\f ]*         # bare value\n 9:     )\n10:    )?\n11:   (?:[\\t\\n\\r\\f ]|/(?!>))*           # possibly followed by a space\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 65usize,
        id: "720de1d35fd5e988",
        pattern: "\n  <[a-zA-Z][^\\t\\n\\r\\f />\\x00]*       # tag name\n  (?:[\\s/]*                          # optional whitespace before attribute name\n    (?:(?<=['\"\\s/])[^\\s/>][^\\s/=>]*  # attribute name\n      (?:\\s*=+\\s*                    # value indicator\n        (?:'[^']*'                   # LITA-enclosed value\n          |\"[^\"]*\"                   # LIT-enclosed value\n          |(?!['\"])[^>\\s]*           # bare value\n         )\n        \\s*                          # possibly followed by a space\n       )?(?:\\s|/(?!>))*\n     )*\n   )?\n  \\s*                                # trailing whitespace\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L73",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:   <[a-zA-Z][^\\t\\n\\r\\f />\\x00]*       # tag name\n 3:   (?:[\\s/]*                          # optional whitespace before attribute name\n 4:     (?:(?<=['\"\\s/])[^\\s/>][^\\s/=>]*  # attribute name\n           ^^^^\n 5:       (?:\\s*=+\\s*                    # value indicator\n 6:         (?:'[^']*'                   # LITA-enclosed value\n 7:           |\"[^\"]*\"                   # LIT-enclosed value\n 8:           |(?!['\"])[^>\\s]*           # bare value\n 9:          )\n10:         \\s*                          # possibly followed by a space\n11:        )?(?:\\s|/(?!>))*\n12:      )*\n13:    )?\n14:   \\s*                                # trailing whitespace\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 67usize,
        id: "9fb43ac0fa926d44",
        pattern: "\n  [a-zA-Z][^\\t\\n\\r\\f />]*           # tag name\n  [\\t\\n\\r\\f /]*                     # optional whitespace before attribute name\n  (?:(?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n    (?:[\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*    # value indicator\n      (?:'[^']*'                    # LITA-enclosed value\n        |\"[^\"]*\"                    # LIT-enclosed value\n        |(?!['\"])[^>\\t\\n\\r\\f ]*     # bare value\n       )\n     )?\n    [\\t\\n\\r\\f /]*                   # possibly followed by a space\n   )*\n   >?\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L57",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:   [a-zA-Z][^\\t\\n\\r\\f />]*           # tag name\n 3:   [\\t\\n\\r\\f /]*                     # optional whitespace before attribute name\n 4:   (?:(?<=['\"\\t\\n\\r\\f /])[^\\t\\n\\r\\f />][^\\t\\n\\r\\f /=>]*  # attribute name\n         ^^^^\n 5:     (?:[\\t\\n\\r\\f ]*=[\\t\\n\\r\\f ]*    # value indicator\n 6:       (?:'[^']*'                    # LITA-enclosed value\n 7:         |\"[^\"]*\"                    # LIT-enclosed value\n 8:         |(?!['\"])[^>\\t\\n\\r\\f ]*     # bare value\n 9:        )\n10:      )?\n11:     [\\t\\n\\r\\f /]*                   # possibly followed by a space\n12:    )*\n13:    >?\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 548usize,
        id: "8b951ab3bbdc9c86",
        pattern: "((?::(?:[a-zA-Z0-9]+[\\-_+:.])*[a-zA-Z0-9]+:`.+?`)|(?:``.+?``)|(?::meta .+:.*)|(?:`.+?\\s*(?<!\\x00)<.*?>`))",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L32",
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
            "regex parse error:\n    ((?::(?:[a-zA-Z0-9]+[\\-_+:.])*[a-zA-Z0-9]+:`.+?`)|(?:``.+?``)|(?::meta .+:.*)|(?:`.+?\\s*(?<!\\x00)<.*?>`))\n                                                                                            ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 564usize,
        id: "68f49d1f5acd8b3f",
        pattern: "((?:^|(?<!\\\\))(?:\\\\\\\\)*)(\\\\?)([?*+^$]|\\\\[bBAZ])",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/urls/utils.py#L81",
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
            "regex parse error:\n    ((?:^|(?<!\\\\))(?:\\\\\\\\)*)(\\\\?)([?*+^$]|\\\\[bBAZ])\n          ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 571usize,
        id: "d8186be127a880ab",
        pattern: "((?<!\\d[edED])[+-])",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1388",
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
            "regex parse error:\n    ((?<!\\d[edED])[+-])\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 640usize,
        id: "3253b1e4bd823e83",
        pattern: "(.*)(?<!\\\\)#\\s*noqa\\s*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/transforms/i18n.py#L96",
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
            "regex parse error:\n    (.*)(?<!\\\\)#\\s*noqa\\s*$\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 824usize,
        id: "a3e20e68d9ba6e66",
        pattern: "(?!-)[a-z\\d-]{1,63}(?<!-)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_urldispatcher.py#L769",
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
            "regex parse error:\n    (?!-)[a-z\\d-]{1,63}(?<!-)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 825usize,
        id: "338cbe29f7c95a26",
        pattern: "(?!-)[a-z\\d-]{1,63}(?<!-)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/handlers.py#L1006",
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
            "regex parse error:\n    (?!-)[a-z\\d-]{1,63}(?<!-)$\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 826usize,
        id: "f13bf184605ce5ac",
        pattern: "(?!-)[a-z\\d\\*-]{1,63}(?<!-)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_urldispatcher.py#L809",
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
            "regex parse error:\n    (?!-)[a-z\\d\\*-]{1,63}(?<!-)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1125usize,
        id: "15ddebbd913dcb1e",
        pattern: "(?<!&)&(?![&\\s])",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/roles.py#L388",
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
            "regex parse error:\n    (?<!&)&(?![&\\s])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1133usize,
        id: "f3057def6e7610f1",
        pattern: "(?<!:):(?!:)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L31",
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
            "regex parse error:\n    (?<!:):(?!:)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1145usize,
        id: "356b798ff4532ea2",
        pattern: "(?<![:\\w\\$\\x5c]):([\\w\\$]+)(?![:\\w\\$])",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L269",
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
            "regex parse error:\n    (?<![:\\w\\$\\x5c]):([\\w\\$]+)(?![:\\w\\$])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1146usize,
        id: "aa6c2e35d99fe367",
        pattern: "(?<![:\\w\\x5c]):(\\w+)(?!:)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/elements.py#L2572",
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
            "regex parse error:\n    (?<![:\\w\\x5c]):(\\w+)(?!:)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 15474usize,
        id: "f095f482b6e40f5f",
        pattern: "(?<![\\w!.])([\\d.]{3,})(?:,\\d+)?\\s*€(?!\\w)",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L34",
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
            "regex parse error:\n    (?<![\\w!.])([\\d.]{3,})(?:,\\d+)?\\s*€(?!\\w)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 15475usize,
        id: "37770e2f55a7b335",
        pattern: "(?<![\\w!.])(\\d+)\\s*(?:m²|mq|m2)\\b",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L39",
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
            "regex parse error:\n    (?<![\\w!.])(\\d+)\\s*(?:m²|mq|m2)\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 15476usize,
        id: "2d72601e9c1487b4",
        pattern: "(?<![\\w!.])(\\d+)\\s*local[ei]\\b",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L40",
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
            "regex parse error:\n    (?<![\\w!.])(\\d+)\\s*local[ei]\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 15473usize,
        id: "654314141abef0bd",
        pattern: "(?<![\\w!.])€\\s*([\\d.]{3,})(?:,\\d+)?",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L33",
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
            "regex parse error:\n    (?<![\\w!.])€\\s*([\\d.]{3,})(?:,\\d+)?\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 15137usize,
        id: "420da4aed1460c1b",
        pattern: "(?<![\\w\"\\[])'?\\[\\d+\\][^!\"\\[\\]]*'?!",
        engine: "Python re",
        url: "https://github.com/baongoc1707/post-math-seo/blob/b45dde12ca4cf60a71f27a2ceeddc29e7ed38bb1/.opencode/skills/xlsx/scripts/recalc.py#L28",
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
            "regex parse error:\n    (?<![\\w\"\\[])'?\\[\\d+\\][^!\"\\[\\]]*'?!\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 15070usize,
        id: "3a49e4dee91c1346",
        pattern: "(?<![\\w@!])@((?:sec|fig|tbl|eq|lst|algo?)-[A-Za-z0-9][\\w-]*)",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/book/tools/audit/checks/unresolved_xref.py#L67",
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
            "regex parse error:\n    (?<![\\w@!])@((?:sec|fig|tbl|eq|lst|algo?)-[A-Za-z0-9][\\w-]*)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1149usize,
        id: "daf3be843e565c73",
        pattern: "(?<![A-Za-z0-9_!@#\\$%&*])@(([A-Za-z0-9_]){20}(?!@))|(?<![A-Za-z0-9_!@#\\$%&*])@(([A-Za-z0-9_]){1,19})(?![A-Za-z0-9_]*@)",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bertweet/tokenization_bertweet.py#L675",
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
            "regex parse error:\n    (?<![A-Za-z0-9_!@#\\$%&*])@(([A-Za-z0-9_]){20}(?!@))|(?<![A-Za-z0-9_!@#\\$%&*])@(([A-Za-z0-9_]){1,19})(?![A-Za-z0-9_]*@)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 15061usize,
        id: "dc0b90b1f0ba30a3",
        pattern: "(?<![A-Za-z0-9_])\\^\\{[^}\\n]{1,40}\\}",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/tools/audit/audit_math_pdf.py#L51",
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
            "regex parse error:\n    (?<![A-Za-z0-9_])\\^\\{[^}\\n]{1,40}\\}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 15062usize,
        id: "f1cd980fc85b6cde",
        pattern: "(?<![A-Za-z0-9_])_\\{[^}\\n]{1,40}\\}",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/tools/audit/audit_math_pdf.py#L52",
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
            "regex parse error:\n    (?<![A-Za-z0-9_])_\\{[^}\\n]{1,40}\\}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 15099usize,
        id: "90629f29a6fc08dd",
        pattern: "(?<![A-Za-z])[A-Za-z]:[\\\\/]",
        engine: "Python re",
        url: "https://github.com/peng-yu523/FaultDiff/blob/0267ea23b9b741d7fa152e80ece4881f2894bb55/scripts/check_release.py#L29",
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
            "regex parse error:\n    (?<![A-Za-z])[A-Za-z]:[\\\\/]\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_3862638a46e33a76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3862638A46E33A76,
        GROUP_NAME,
        "count_python_single_quoted_strings_or_3862638a46e33a76"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3862638a46e33a76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3862638a46e33a76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3862638a46e33a76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3862638a46e33a76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3862638a46e33a76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3862638a46e33a76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3862638a46e33a76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3862638a46e33a76)]
    #[bench::space_run(args = (8usize), setup = setup_native_3862638a46e33a76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3862638a46e33a76)]
    #[bench::alternating(args = (10usize), setup = setup_native_3862638a46e33a76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3862638a46e33a76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3862638a46e33a76)]
    fn native_3862638a46e33a76(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3862638a46e33a76"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8abce141b71b1727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ABCE141B71B1727,
        GROUP_NAME,
        "count_python_a_a_za_z_8abce141b71b1727"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8abce141b71b1727)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8abce141b71b1727)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8abce141b71b1727)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8abce141b71b1727)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8abce141b71b1727)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8abce141b71b1727)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8abce141b71b1727)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8abce141b71b1727)]
    #[bench::space_run(args = (8usize), setup = setup_native_8abce141b71b1727)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8abce141b71b1727)]
    #[bench::alternating(args = (10usize), setup = setup_native_8abce141b71b1727)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8abce141b71b1727)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8abce141b71b1727)]
    fn native_8abce141b71b1727(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8abce141b71b1727"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70944227cd59f506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70944227CD59F506,
        GROUP_NAME,
        "count_python_a_za_z_d_70944227cd59f506"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70944227cd59f506)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70944227cd59f506)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70944227cd59f506)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70944227cd59f506)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70944227cd59f506)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70944227cd59f506)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70944227cd59f506)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70944227cd59f506)]
    #[bench::space_run(args = (8usize), setup = setup_native_70944227cd59f506)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70944227cd59f506)]
    #[bench::alternating(args = (10usize), setup = setup_native_70944227cd59f506)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70944227cd59f506)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70944227cd59f506)]
    fn native_70944227cd59f506(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70944227cd59f506"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6baaaaabbd057929(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BAAAAABBD057929,
        GROUP_NAME,
        "count_python_start_of_the_string_6baaaaabbd057929"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::space_run(args = (8usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::alternating(args = (10usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6baaaaabbd057929)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6baaaaabbd057929)]
    fn native_6baaaaabbd057929(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6baaaaabbd057929"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cb2e6e4232878a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CB2E6E4232878A9,
        GROUP_NAME,
        "count_python_a_za_z0_9_4cb2e6e4232878a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cb2e6e4232878a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cb2e6e4232878a9)]
    fn native_4cb2e6e4232878a9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cb2e6e4232878a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d998b9c4e27af6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D998B9C4E27AF6F9,
        GROUP_NAME,
        "count_python_t_n_r_f_d998b9c4e27af6f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d998b9c4e27af6f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d998b9c4e27af6f9)]
    fn native_d998b9c4e27af6f9(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d998b9c4e27af6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_720de1d35fd5e988(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_720DE1D35FD5E988,
        GROUP_NAME,
        "count_python_a_za_z_t_720de1d35fd5e988"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::zero_run(args = (7usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::space_run(args = (8usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::newline_run(args = (9usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::alternating(args = (10usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_720de1d35fd5e988)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_720de1d35fd5e988)]
    fn native_720de1d35fd5e988(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_720de1d35fd5e988"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fb43ac0fa926d44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FB43AC0FA926D44,
        GROUP_NAME,
        "count_python_a_za_z_t_9fb43ac0fa926d44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fb43ac0fa926d44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fb43ac0fa926d44)]
    fn native_9fb43ac0fa926d44(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fb43ac0fa926d44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b951ab3bbdc9c86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B951AB3BBDC9C86,
        GROUP_NAME,
        "count_python_a_za_z0_9_8b951ab3bbdc9c86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b951ab3bbdc9c86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b951ab3bbdc9c86)]
    fn native_8b951ab3bbdc9c86(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b951ab3bbdc9c86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68f49d1f5acd8b3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68F49D1F5ACD8B3F,
        GROUP_NAME,
        "count_python_bbaz_68f49d1f5acd8b3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68f49d1f5acd8b3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68f49d1f5acd8b3f)]
    fn native_68f49d1f5acd8b3f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68f49d1f5acd8b3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8186be127a880ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8186BE127A880AB,
        GROUP_NAME,
        "count_python_d_eded_d8186be127a880ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8186be127a880ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8186be127a880ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8186be127a880ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8186be127a880ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8186be127a880ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8186be127a880ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8186be127a880ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8186be127a880ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8186be127a880ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8186be127a880ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8186be127a880ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8186be127a880ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8186be127a880ab)]
    fn native_d8186be127a880ab(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8186be127a880ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3253b1e4bd823e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3253B1E4BD823E83,
        GROUP_NAME,
        "count_python_s_noqa_s_3253b1e4bd823e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::space_run(args = (8usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::alternating(args = (10usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3253b1e4bd823e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3253b1e4bd823e83)]
    fn native_3253b1e4bd823e83(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3253b1e4bd823e83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3e20e68d9ba6e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3E20E68D9BA6E66,
        GROUP_NAME,
        "count_python_a_z_d_1_a3e20e68d9ba6e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3e20e68d9ba6e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3e20e68d9ba6e66)]
    fn native_a3e20e68d9ba6e66(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3e20e68d9ba6e66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_338cbe29f7c95a26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_338CBE29F7C95A26,
        GROUP_NAME,
        "count_python_a_z_d_1_338cbe29f7c95a26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::space_run(args = (8usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::alternating(args = (10usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_338cbe29f7c95a26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_338cbe29f7c95a26)]
    fn native_338cbe29f7c95a26(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_338cbe29f7c95a26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f13bf184605ce5ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F13BF184605CE5AC,
        GROUP_NAME,
        "count_python_a_z_d_1_f13bf184605ce5ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f13bf184605ce5ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f13bf184605ce5ac)]
    fn native_f13bf184605ce5ac(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f13bf184605ce5ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15ddebbd913dcb1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_15DDEBBD913DCB1E, GROUP_NAME, "count_python_s_15ddebbd913dcb1e")]
    #[bench::empty(args = (0usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15ddebbd913dcb1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15ddebbd913dcb1e)]
    fn native_15ddebbd913dcb1e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15ddebbd913dcb1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3057def6e7610f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3057DEF6E7610F1,
        GROUP_NAME,
        "count_python_pattern_f3057def6e7610f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3057def6e7610f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3057def6e7610f1)]
    fn native_f3057def6e7610f1(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3057def6e7610f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_356b798ff4532ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_356B798FF4532EA2,
        GROUP_NAME,
        "count_python_w_x5c_w_w_356b798ff4532ea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::space_run(args = (8usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::alternating(args = (10usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_356b798ff4532ea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_356b798ff4532ea2)]
    fn native_356b798ff4532ea2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_356b798ff4532ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa6c2e35d99fe367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA6C2E35D99FE367,
        GROUP_NAME,
        "count_python_w_x5c_w_aa6c2e35d99fe367"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa6c2e35d99fe367)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa6c2e35d99fe367)]
    fn native_aa6c2e35d99fe367(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa6c2e35d99fe367"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f095f482b6e40f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F095F482B6E40F5F,
        GROUP_NAME,
        "count_python_w_d_3_d_f095f482b6e40f5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f095f482b6e40f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f095f482b6e40f5f)]
    fn native_f095f482b6e40f5f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f095f482b6e40f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37770e2f55a7b335(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37770E2F55A7B335,
        GROUP_NAME,
        "count_python_w_d_s_m_37770e2f55a7b335"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::space_run(args = (8usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::alternating(args = (10usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37770e2f55a7b335)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37770e2f55a7b335)]
    fn native_37770e2f55a7b335(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37770e2f55a7b335"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d72601e9c1487b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D72601E9C1487B4,
        GROUP_NAME,
        "count_python_w_d_s_local_2d72601e9c1487b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d72601e9c1487b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d72601e9c1487b4)]
    fn native_2d72601e9c1487b4(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d72601e9c1487b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_654314141abef0bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_654314141ABEF0BD,
        GROUP_NAME,
        "count_python_w_s_d_3_654314141abef0bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_654314141abef0bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_654314141abef0bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_654314141abef0bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_654314141abef0bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_654314141abef0bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_654314141abef0bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_654314141abef0bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_654314141abef0bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_654314141abef0bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_654314141abef0bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_654314141abef0bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_654314141abef0bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_654314141abef0bd)]
    fn native_654314141abef0bd(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_654314141abef0bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_420da4aed1460c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_420DA4AED1460C1B,
        GROUP_NAME,
        "count_python_w_d_420da4aed1460c1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_420da4aed1460c1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_420da4aed1460c1b)]
    fn native_420da4aed1460c1b(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_420da4aed1460c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a49e4dee91c1346(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A49E4DEE91C1346,
        GROUP_NAME,
        "count_python_w_sec_fig_tbl_3a49e4dee91c1346"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a49e4dee91c1346)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a49e4dee91c1346)]
    fn native_3a49e4dee91c1346(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a49e4dee91c1346"
        );
        std::hint::black_box(result)
    }
    fn setup_native_daf3be843e565c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAF3BE843E565C73,
        GROUP_NAME,
        "count_python_a_za_z0_9_daf3be843e565c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_daf3be843e565c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_daf3be843e565c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_daf3be843e565c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_daf3be843e565c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_daf3be843e565c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_daf3be843e565c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_daf3be843e565c73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_daf3be843e565c73)]
    #[bench::space_run(args = (8usize), setup = setup_native_daf3be843e565c73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_daf3be843e565c73)]
    #[bench::alternating(args = (10usize), setup = setup_native_daf3be843e565c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_daf3be843e565c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_daf3be843e565c73)]
    fn native_daf3be843e565c73(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_daf3be843e565c73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc0b90b1f0ba30a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC0B90B1F0BA30A3,
        GROUP_NAME,
        "count_python_a_za_z0_9_dc0b90b1f0ba30a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc0b90b1f0ba30a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc0b90b1f0ba30a3)]
    fn native_dc0b90b1f0ba30a3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc0b90b1f0ba30a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1cd980fc85b6cde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1CD980FC85B6CDE,
        GROUP_NAME,
        "count_python_a_za_z0_9_f1cd980fc85b6cde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1cd980fc85b6cde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1cd980fc85b6cde)]
    fn native_f1cd980fc85b6cde(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1cd980fc85b6cde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90629f29a6fc08dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90629F29A6FC08DD,
        GROUP_NAME,
        "count_python_a_za_z_a_90629f29a6fc08dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90629f29a6fc08dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90629f29a6fc08dd)]
    fn native_90629f29a6fc08dd(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90629f29a6fc08dd"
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
                criterion::BenchmarkId::new(NATIVE_3862638A46E33A76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3862638a46e33a76(regime);
                    bencher.iter(|| native_3862638a46e33a76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ABCE141B71B1727.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8abce141b71b1727(regime);
                    bencher.iter(|| native_8abce141b71b1727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70944227CD59F506.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70944227cd59f506(regime);
                    bencher.iter(|| native_70944227cd59f506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BAAAAABBD057929.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6baaaaabbd057929(regime);
                    bencher.iter(|| native_6baaaaabbd057929(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CB2E6E4232878A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cb2e6e4232878a9(regime);
                    bencher.iter(|| native_4cb2e6e4232878a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D998B9C4E27AF6F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d998b9c4e27af6f9(regime);
                    bencher.iter(|| native_d998b9c4e27af6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_720DE1D35FD5E988.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_720de1d35fd5e988(regime);
                    bencher.iter(|| native_720de1d35fd5e988(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FB43AC0FA926D44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fb43ac0fa926d44(regime);
                    bencher.iter(|| native_9fb43ac0fa926d44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B951AB3BBDC9C86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b951ab3bbdc9c86(regime);
                    bencher.iter(|| native_8b951ab3bbdc9c86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68F49D1F5ACD8B3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68f49d1f5acd8b3f(regime);
                    bencher.iter(|| native_68f49d1f5acd8b3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8186BE127A880AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8186be127a880ab(regime);
                    bencher.iter(|| native_d8186be127a880ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3253B1E4BD823E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3253b1e4bd823e83(regime);
                    bencher.iter(|| native_3253b1e4bd823e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3E20E68D9BA6E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3e20e68d9ba6e66(regime);
                    bencher.iter(|| native_a3e20e68d9ba6e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_338CBE29F7C95A26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_338cbe29f7c95a26(regime);
                    bencher.iter(|| native_338cbe29f7c95a26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F13BF184605CE5AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f13bf184605ce5ac(regime);
                    bencher.iter(|| native_f13bf184605ce5ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15DDEBBD913DCB1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15ddebbd913dcb1e(regime);
                    bencher.iter(|| native_15ddebbd913dcb1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3057DEF6E7610F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3057def6e7610f1(regime);
                    bencher.iter(|| native_f3057def6e7610f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_356B798FF4532EA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_356b798ff4532ea2(regime);
                    bencher.iter(|| native_356b798ff4532ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA6C2E35D99FE367.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa6c2e35d99fe367(regime);
                    bencher.iter(|| native_aa6c2e35d99fe367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F095F482B6E40F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f095f482b6e40f5f(regime);
                    bencher.iter(|| native_f095f482b6e40f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37770E2F55A7B335.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37770e2f55a7b335(regime);
                    bencher.iter(|| native_37770e2f55a7b335(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D72601E9C1487B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d72601e9c1487b4(regime);
                    bencher.iter(|| native_2d72601e9c1487b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_654314141ABEF0BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_654314141abef0bd(regime);
                    bencher.iter(|| native_654314141abef0bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_420DA4AED1460C1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_420da4aed1460c1b(regime);
                    bencher.iter(|| native_420da4aed1460c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A49E4DEE91C1346.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a49e4dee91c1346(regime);
                    bencher.iter(|| native_3a49e4dee91c1346(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAF3BE843E565C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_daf3be843e565c73(regime);
                    bencher.iter(|| native_daf3be843e565c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC0B90B1F0BA30A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc0b90b1f0ba30a3(regime);
                    bencher.iter(|| native_dc0b90b1f0ba30a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1CD980FC85B6CDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1cd980fc85b6cde(regime);
                    bencher.iter(|| native_f1cd980fc85b6cde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90629F29A6FC08DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90629f29a6fc08dd(regime);
                    bencher.iter(|| native_90629f29a6fc08dd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3862638A46E33A76 , NATIVE_8ABCE141B71B1727 , NATIVE_70944227CD59F506 , NATIVE_6BAAAAABBD057929 , NATIVE_4CB2E6E4232878A9 , NATIVE_D998B9C4E27AF6F9 , NATIVE_720DE1D35FD5E988 , NATIVE_9FB43AC0FA926D44 , NATIVE_8B951AB3BBDC9C86 , NATIVE_68F49D1F5ACD8B3F , NATIVE_D8186BE127A880AB , NATIVE_3253B1E4BD823E83 , NATIVE_A3E20E68D9BA6E66 , NATIVE_338CBE29F7C95A26 , NATIVE_F13BF184605CE5AC , NATIVE_15DDEBBD913DCB1E , NATIVE_F3057DEF6E7610F1 , NATIVE_356B798FF4532EA2 , NATIVE_AA6C2E35D99FE367 , NATIVE_F095F482B6E40F5F , NATIVE_37770E2F55A7B335 , NATIVE_2D72601E9C1487B4 , NATIVE_654314141ABEF0BD , NATIVE_420DA4AED1460C1B , NATIVE_3A49E4DEE91C1346 , NATIVE_DAF3BE843E565C73 , NATIVE_DC0B90B1F0BA30A3 , NATIVE_F1CD980FC85B6CDE , NATIVE_90629F29A6FC08DD] , } , } ,);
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
