//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_lookahead_000";
regexity::regex!(
    Native0,
    "\n    (?:\n        (?P<fill>.)?\n        (?P<align>[<>=^])\n    )?\n    (?P<sign>[-+ ]?)\n    (?P<no_neg_zero>z)?\n    (?P<alt>\\#)?\n    # A '0' that's *not* followed by another digit is parsed as a minimum width\n    # rather than a zeropad flag.\n    (?P<zeropad>0(?=[0-9]))?\n    (?P<minimumwidth>[0-9]+)?\n    (?P<thousands_sep>[,_])?\n    (?:\\.\n        (?=[,_0-9])  # lookahead for digit or separator\n        (?P<precision>[0-9]+)?\n        (?P<frac_separators>[,_])?\n    )?\n    (?P<presentation_type>[eEfFgG%])\n",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\n    \\\"\"\" [^\"\\\\]* (?:\n                     (?: \\\\. | \"(?!\"\") )\n                     [^\"\\\\]*\n                 )*\n    (?: \\\"\"\" )?\n\n|   \" [^\"\\\\\\n]* (?: \\\\. [^\"\\\\\\n]* )* \"?\n\n|   ''' [^'\\\\]* (?:\n                   (?: \\\\. | '(?!'') )\n                   [^'\\\\]*\n                )*\n    (?: ''' )?\n\n|   ' [^'\\\\\\n]* (?: \\\\. [^'\\\\\\n]* )* '?\n",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\n    \\A\\s*                                  # optional whitespace at the start,\n    (?P<sign>[-+]?)                        # an optional sign, then\n    (?=\\d|\\.\\d)                            # lookahead for digit or .digit\n    (?P<num>\\d*|\\d+(_\\d+)*)                # numerator (possibly empty)\n    (?:                                    # followed by\n       (?:\\s*/\\s*(?P<denom>\\d+(_\\d+)*))?   # an optional denominator\n    |                                      # or\n       (?:\\.(?P<decimal>\\d*|\\d+(_\\d+)*))?  # an optional fractional part\n       (?:E(?P<exp>[-+]?\\d+(_\\d+)*))?      # and optional exponent\n    )\n    \\s*\\z                                  # and optional whitespace to finish\n",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\n(?![}\n])(?=[^{]*})", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "        # A numeric string consists of:\n#    \\s*\n    (?P<sign>[-+])?              # an optional sign, followed by either...\n    (\n        (?=\\d|\\.\\d)              # ...a number (with at least one digit)\n        (?P<int>\\d*)             # having a (possibly empty) integer part\n        (\\.(?P<frac>\\d*))?       # followed by an optional fractional part\n        (E(?P<exp>[-+]?\\d+))?    # followed by an optional exponent, or...\n    |\n        Inf(inity)?              # ...an infinity, or...\n    |\n        (?P<signal>s)?           # ...an (optionally signaling)\n        NaN                      # NaN\n        (?P<diag>\\d*)            # with (possibly empty) diagnostic info.\n    )\n#    \\s*\n    \\z\n",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, " at 0x[0-9a-f]{8,16}(?=>)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "#### AI Assistance Disclosure[^\\n]*\\n(.*?)(?=\\r?\\n####|\\Z)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "#### Trac ticket number[^\\n]*\\n(.*?)(?=\\r?\\n####|\\Z)",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "#### Branch description[ \\t]*\\r?\\n(.*?)(?=\\r?\\n####|\\Z)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "#### Checklist[ \\t]*\\r?\\n(.*?)(?=\\r?\\n####|\\Z)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "%(?![0-9A-Fa-f]{2})", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "'s|'t|'re|'ve|'m|'ll|'d| ?\\p{L}+| ?\\p{N}+| ?[^\\s\\p{L}\\p{N}]+|\\s+(?!\\S)|\\s+",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(## Activity Log.*?)(?=\\n## |\\Z)",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(%{0,2}\n    (?!\\d)[\\w*]+            # Variable name\n    (\\.(?!\\d)[\\w*]+|\\[-?[0-9]+\\])*       # .etc.etc or [0], we only support literal integers.\n    )\n    (\\?\\??)$                # ? or ??\n    ",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "((?:(?!是)[\\u4e00-\\u9fff]){1,12}(?:路|街|大道)(?:[一二三四五六七八九十0-9]+段)?(?:(?:\\d+|[一二三四五六七八九十]+)(?:巷|弄)){0,3}(?:\\d+|[一二三四五六七八九十]+)號)",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(.*?)\\$(\\$?[\\w\\.]+)(?=([^']*'[^']*')*[^']*$)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(?!<=\\d)(\\.)(?!\\d)", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?!^)([A-Z]+)", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?:(?P<ipv4>(?:\\d{1,3}\\.){3}\\d{1,3})(?=$|[/:#?])|(?P<ipv6>\\[[A-F0-9]*:[A-F0-9:]+\\])(?=$|[/:#?])|(?P<domain>[^\\s/:?#]+))?(?::(?P<port>\\d+))?",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?:(?P<kwname>[a-zA-Z_]\\w*)\\s*=(?=[^=]|$))?",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?=[\"\\'\\\\%])|[\\n\\r\\t\\000-\\031]",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?x)\n                \\s{4}(?P<opt>-(?:,\\s|[^\\s])+)\n                (?:\\s(?P<meta>(?:[^\\s]|\\s(?!\\s))+))?\n                (\\s{2,}(?P<desc>.+))?\n            ",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?x)\n            (\n            \"(?:[^\"]|\\\\\")+\"\n            |\n            '(?:[^']|\\\\')+'\n            |\n            [^'\",]+\n            )(?=,|\\s*$)\n        ",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?x)\n            (?P<name>[^+:]+)\n            (?:\\s*\\+\\s*(?P<keyring>[^:]+))?\n            (?:\\s*:\\s*(?!:)(?P<profile>.+?))?\n            (?:\\s*::\\s*(?P<container>.+))?\n        ",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?m)#EXT-X-MEDIA-SEQUENCE:(?!0$)",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)([a-z0-9_\\-.]+?)-(?=\\d)([a-z0-9_.!+-]+)",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?sm)^# USAGE AND OPTIONS\\n.+?(?=^# )",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?ms)^### ([a-z][a-z0-9-]*(?: / [a-z][a-z0-9-]*)?)\\n(.*?)(?=^### |^## |\\Z)",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?m)^###.+\\n+(?=#)", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)^(?=[MDCLXVI])M*(C[MD]|D?C{0,4})(X[CL]|L?X{0,4})(I[XV]|V?I{0,4})$",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "([0-9A-Za-z])_(?=[0-9A-Z])", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "([a-zA-Z][^\\t\\n\\r\\f />]*)(?:[\\t\\n\\r\\f ]|/(?!>))*",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 40usize,
        id: "1038773072f1fcaa",
        pattern: "\n    (?:\n        (?P<fill>.)?\n        (?P<align>[<>=^])\n    )?\n    (?P<sign>[-+ ]?)\n    (?P<no_neg_zero>z)?\n    (?P<alt>\\#)?\n    # A '0' that's *not* followed by another digit is parsed as a minimum width\n    # rather than a zeropad flag.\n    (?P<zeropad>0(?=[0-9]))?\n    (?P<minimumwidth>[0-9]+)?\n    (?P<thousands_sep>[,_])?\n    (?:\\.\n        (?=[,_0-9])  # lookahead for digit or separator\n        (?P<precision>[0-9]+)?\n        (?P<frac_separators>[,_])?\n    )?\n    (?P<presentation_type>[eEfFgG%])\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/fractions.py#L160",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:     (?:\n 3:         (?P<fill>.)?\n 4:         (?P<align>[<>=^])\n 5:     )?\n 6:     (?P<sign>[-+ ]?)\n 7:     (?P<no_neg_zero>z)?\n 8:     (?P<alt>\\#)?\n 9:     # A '0' that's *not* followed by another digit is parsed as a minimum width\n10:     # rather than a zeropad flag.\n11:     (?P<zeropad>0(?=[0-9]))?\n                     ^^^\n12:     (?P<minimumwidth>[0-9]+)?\n13:     (?P<thousands_sep>[,_])?\n14:     (?:\\.\n15:         (?=[,_0-9])  # lookahead for digit or separator\n16:         (?P<precision>[0-9]+)?\n17:         (?P<frac_separators>[,_])?\n18:     )?\n19:     (?P<presentation_type>[eEfFgG%])\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 54usize,
        id: "8afea9ec559a6c7c",
        pattern: "\n    \\\"\"\" [^\"\\\\]* (?:\n                     (?: \\\\. | \"(?!\"\") )\n                     [^\"\\\\]*\n                 )*\n    (?: \\\"\"\" )?\n\n|   \" [^\"\\\\\\n]* (?: \\\\. [^\"\\\\\\n]* )* \"?\n\n|   ''' [^'\\\\]* (?:\n                   (?: \\\\. | '(?!'') )\n                   [^'\\\\]*\n                )*\n    (?: ''' )?\n\n|   ' [^'\\\\\\n]* (?: \\\\. [^'\\\\\\n]* )* '?\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/pyparse.py#L53",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:     \\\"\"\" [^\"\\\\]* (?:\n 3:                      (?: \\\\. | \"(?!\"\") )\n                                    ^^^\n 4:                      [^\"\\\\]*\n 5:                  )*\n 6:     (?: \\\"\"\" )?\n 7: \n 8: |   \" [^\"\\\\\\n]* (?: \\\\. [^\"\\\\\\n]* )* \"?\n 9: \n10: |   ''' [^'\\\\]* (?:\n11:                    (?: \\\\. | '(?!'') )\n12:                    [^'\\\\]*\n13:                 )*\n14:     (?: ''' )?\n15: \n16: |   ' [^'\\\\\\n]* (?: \\\\. [^'\\\\\\n]* )* '?\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 55usize,
        id: "1f7812cc4881d316",
        pattern: "\n    \\A\\s*                                  # optional whitespace at the start,\n    (?P<sign>[-+]?)                        # an optional sign, then\n    (?=\\d|\\.\\d)                            # lookahead for digit or .digit\n    (?P<num>\\d*|\\d+(_\\d+)*)                # numerator (possibly empty)\n    (?:                                    # followed by\n       (?:\\s*/\\s*(?P<denom>\\d+(_\\d+)*))?   # an optional denominator\n    |                                      # or\n       (?:\\.(?P<decimal>\\d*|\\d+(_\\d+)*))?  # an optional fractional part\n       (?:E(?P<exp>[-+]?\\d+(_\\d+)*))?      # and optional exponent\n    )\n    \\s*\\z                                  # and optional whitespace to finish\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/fractions.py#L56",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \n 2:     \\A\\s*                                  # optional whitespace at the start,\n 3:     (?P<sign>[-+]?)                        # an optional sign, then\n 4:     (?=\\d|\\.\\d)                            # lookahead for digit or .digit\n        ^^^\n 5:     (?P<num>\\d*|\\d+(_\\d+)*)                # numerator (possibly empty)\n 6:     (?:                                    # followed by\n 7:        (?:\\s*/\\s*(?P<denom>\\d+(_\\d+)*))?   # an optional denominator\n 8:     |                                      # or\n 9:        (?:\\.(?P<decimal>\\d*|\\d+(_\\d+)*))?  # an optional fractional part\n10:        (?:E(?P<exp>[-+]?\\d+(_\\d+)*))?      # and optional exponent\n11:     )\n12:     \\s*\\z                                  # and optional whitespace to finish\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 70usize,
        id: "7c2f4ada5d727a26",
        pattern: "\n(?![}\n])(?=[^{]*})",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/contentviews/_view_css.py#L46",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: \n2: (?![}\n   ^^^\n3: ])(?=[^{]*})\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 84usize,
        id: "ee4e262c1b0cd59a",
        pattern: "        # A numeric string consists of:\n#    \\s*\n    (?P<sign>[-+])?              # an optional sign, followed by either...\n    (\n        (?=\\d|\\.\\d)              # ...a number (with at least one digit)\n        (?P<int>\\d*)             # having a (possibly empty) integer part\n        (\\.(?P<frac>\\d*))?       # followed by an optional fractional part\n        (E(?P<exp>[-+]?\\d+))?    # followed by an optional exponent, or...\n    |\n        Inf(inity)?              # ...an infinity, or...\n    |\n        (?P<signal>s)?           # ...an (optionally signaling)\n        NaN                      # NaN\n        (?P<diag>\\d*)            # with (possibly empty) diagnostic info.\n    )\n#    \\s*\n    \\z\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_pydecimal.py#L6118",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1:         # A numeric string consists of:\n 2: #    \\s*\n 3:     (?P<sign>[-+])?              # an optional sign, followed by either...\n 4:     (\n 5:         (?=\\d|\\.\\d)              # ...a number (with at least one digit)\n            ^^^\n 6:         (?P<int>\\d*)             # having a (possibly empty) integer part\n 7:         (\\.(?P<frac>\\d*))?       # followed by an optional fractional part\n 8:         (E(?P<exp>[-+]?\\d+))?    # followed by an optional exponent, or...\n 9:     |\n10:         Inf(inity)?              # ...an infinity, or...\n11:     |\n12:         (?P<signal>s)?           # ...an (optionally signaling)\n13:         NaN                      # NaN\n14:         (?P<diag>\\d*)            # with (possibly empty) diagnostic info.\n15:     )\n16: #    \\s*\n17:     \\z\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 219usize,
        id: "8b5e436f3cef952a",
        pattern: " at 0x[0-9a-f]{8,16}(?=>)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/inspect.py#L66",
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
            "regex parse error:\n     at 0x[0-9a-f]{8,16}(?=>)\n                        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 308usize,
        id: "10337ef432571f2a",
        pattern: "#### AI Assistance Disclosure[^\\n]*\\n(.*?)(?=\\r?\\n####|\\Z)",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L357",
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
            "regex parse error:\n    #### AI Assistance Disclosure[^\\n]*\\n(.*?)(?=\\r?\\n####|\\Z)\n                                              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 311usize,
        id: "50374320b2f2160a",
        pattern: "#### Trac ticket number[^\\n]*\\n(.*?)(?=\\r?\\n####|\\Z)",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L218",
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
            "regex parse error:\n    #### Trac ticket number[^\\n]*\\n(.*?)(?=\\r?\\n####|\\Z)\n                                        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 309usize,
        id: "bfb346b2fb0aa086",
        pattern: "#### Branch description[ \\t]*\\r?\\n(.*?)(?=\\r?\\n####|\\Z)",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L334",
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
            "regex parse error:\n    #### Branch description[ \\t]*\\r?\\n(.*?)(?=\\r?\\n####|\\Z)\n                                           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 310usize,
        id: "f43b0c177786324a",
        pattern: "#### Checklist[ \\t]*\\r?\\n(.*?)(?=\\r?\\n####|\\Z)",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L393",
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
            "regex parse error:\n    #### Checklist[ \\t]*\\r?\\n(.*?)(?=\\r?\\n####|\\Z)\n                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 15372usize,
        id: "47919ff272545e9b",
        pattern: "%(?![0-9A-Fa-f]{2})",
        engine: "Python re",
        url: "https://github.com/Valstorm-Corp/valstorm-hermes-skills/blob/fdc66bd1b370a8061cb1db3139160973783de90b/orchestrator/skills/github/github-auth/scripts/git-credential-token.py#L11",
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
            "regex parse error:\n    %(?![0-9A-Fa-f]{2})\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 484usize,
        id: "f7b4d8c748b24397",
        pattern: "'s|'t|'re|'ve|'m|'ll|'d| ?\\p{L}+| ?\\p{N}+| ?[^\\s\\p{L}\\p{N}]+|\\s+(?!\\S)|\\s+",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clvp/tokenization_clvp.py#L163",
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
            "regex parse error:\n    's|'t|'re|'ve|'m|'ll|'d| ?\\p{L}+| ?\\p{N}+| ?[^\\s\\p{L}\\p{N}]+|\\s+(?!\\S)|\\s+\n                                                                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 15507usize,
        id: "797b7b53d8a619ad",
        pattern: "(## Activity Log.*?)(?=\\n## |\\Z)",
        engine: "Python re",
        url: "https://github.com/kameas-ai/kenaz-ml/blob/ab59bba1abc12e2b5ffc1e7ec699de698212eddf/.kittify/scripts/tasks/task_helpers_shared.py#L489",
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
            "regex parse error:\n    (## Activity Log.*?)(?=\\n## |\\Z)\n                        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 524usize,
        id: "b6e3b03ba5b04261",
        pattern: "(%{0,2}\n    (?!\\d)[\\w*]+            # Variable name\n    (\\.(?!\\d)[\\w*]+|\\[-?[0-9]+\\])*       # .etc.etc or [0], we only support literal integers.\n    )\n    (\\?\\??)$                # ? or ??\n    ",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L580",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (%{0,2}\n2:     (?!\\d)[\\w*]+            # Variable name\n       ^^^\n3:     (\\.(?!\\d)[\\w*]+|\\[-?[0-9]+\\])*       # .etc.etc or [0], we only support literal integers.\n4:     )\n5:     (\\?\\??)$                # ? or ??\n6:     \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 15370usize,
        id: "b70db977556d4fe6",
        pattern: "((?:(?!是)[\\u4e00-\\u9fff]){1,12}(?:路|街|大道)(?:[一二三四五六七八九十0-9]+段)?(?:(?:\\d+|[一二三四五六七八九十]+)(?:巷|弄)){0,3}(?:\\d+|[一二三四五六七八九十]+)號)",
        engine: "Python re",
        url: "https://github.com/dannytsao/PersonalKM/blob/71941a55f6dd4254e8f906de8990cc01ea8cec31/src/personalkm/capture/link_processor.py#L94",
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
            "regex parse error:\n    ((?:(?!是)[\\u4e00-\\u9fff]){1,12}(?:路|街|大道)(?:[一二三四五六七八九十0-9]+段)?(?:(?:\\d+|[一二三四五六七八九十]+)(?:巷|弄)){0,3}(?:\\d+|[一二三四五六七八九十]+)號)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 683usize,
        id: "10282aca53a98892",
        pattern: "(.*?)\\$(\\$?[\\w\\.]+)(?=([^']*'[^']*')*[^']*$)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/utils/text.py#L537",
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
            "regex parse error:\n    (.*?)\\$(\\$?[\\w\\.]+)(?=([^']*'[^']*')*[^']*$)\n                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 14917usize,
        id: "b120850630c3a941",
        pattern: "(?!<=\\d)(\\.)(?!\\d)",
        engine: "Python re",
        url: "https://github.com/cvlab-columbia/viper/blob/09fe3465224766860d8dd4ec48db942f22b05092/datasets/gqa.py#L123",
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
            "regex parse error:\n    (?!<=\\d)(\\.)(?!\\d)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 828usize,
        id: "66ab7249b4335728",
        pattern: "(?!^)([A-Z]+)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/hooks.py#L38",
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
            "regex parse error:\n    (?!^)([A-Z]+)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 860usize,
        id: "3c86ce40b417d004",
        pattern: "(?:(?P<ipv4>(?:\\d{1,3}\\.){3}\\d{1,3})(?=$|[/:#?])|(?P<ipv6>\\[[A-F0-9]*:[A-F0-9:]+\\])(?=$|[/:#?])|(?P<domain>[^\\s/:?#]+))?(?::(?P<port>\\d+))?",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/v1/networks.py#L164",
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
            "regex parse error:\n    (?:(?P<ipv4>(?:\\d{1,3}\\.){3}\\d{1,3})(?=$|[/:#?])|(?P<ipv6>\\[[A-F0-9]*:[A-F0-9:]+\\])(?=$|[/:#?])|(?P<domain>[^\\s/:?#]+))?(?::(?P<port>\\d+))?\n                                        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 15024usize,
        id: "d01021f6568d9cf3",
        pattern: "(?:(?P<kwname>[a-zA-Z_]\\w*)\\s*=(?=[^=]|$))?",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L106",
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
            "regex parse error:\n    (?:(?P<kwname>[a-zA-Z_]\\w*)\\s*=(?=[^=]|$))?\n                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1382usize,
        id: "8f3d5acd2029c1fb",
        pattern: "(?=[\"\\'\\\\%])|[\\n\\r\\t\\000-\\031]",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_arff.py#L167",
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
            "regex parse error:\n    (?=[\"\\'\\\\%])|[\\n\\r\\t\\000-\\031]\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1757usize,
        id: "7c5b340bd25dc62c",
        pattern: "(?x)\n                \\s{4}(?P<opt>-(?:,\\s|[^\\s])+)\n                (?:\\s(?P<meta>(?:[^\\s]|\\s(?!\\s))+))?\n                (\\s{2,}(?P<desc>.+))?\n            ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/prepare_manpage.py#L92",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?x)\n2:                 \\s{4}(?P<opt>-(?:,\\s|[^\\s])+)\n3:                 (?:\\s(?P<meta>(?:[^\\s]|\\s(?!\\s))+))?\n                                            ^^^\n4:                 (\\s{2,}(?P<desc>.+))?\n5:             \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1758usize,
        id: "19a22c51d97daf94",
        pattern: "(?x)\n            (\n            \"(?:[^\"]|\\\\\")+\"\n            |\n            '(?:[^']|\\\\')+'\n            |\n            [^'\",]+\n            )(?=,|\\s*$)\n        ",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/excel.py#L419",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?x)\n2:             (\n3:             \"(?:[^\"]|\\\\\")+\"\n4:             |\n5:             '(?:[^']|\\\\')+'\n6:             |\n7:             [^'\",]+\n8:             )(?=,|\\s*$)\n                ^^^\n9:         \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1759usize,
        id: "af756f99503345d2",
        pattern: "(?x)\n            (?P<name>[^+:]+)\n            (?:\\s*\\+\\s*(?P<keyring>[^:]+))?\n            (?:\\s*:\\s*(?!:)(?P<profile>.+?))?\n            (?:\\s*::\\s*(?P<container>.+))?\n        ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/__init__.py#L397",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?x)\n2:             (?P<name>[^+:]+)\n3:             (?:\\s*\\+\\s*(?P<keyring>[^:]+))?\n4:             (?:\\s*:\\s*(?!:)(?P<profile>.+?))?\n                         ^^^\n5:             (?:\\s*::\\s*(?P<container>.+))?\n6:         \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1642usize,
        id: "01924c78ddc0b335",
        pattern: "(?m)#EXT-X-MEDIA-SEQUENCE:(?!0$)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/downloader/hls.py#L110",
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
            "regex parse error:\n    (?m)#EXT-X-MEDIA-SEQUENCE:(?!0$)\n                              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 1455usize,
        id: "6d57f711a2db624f",
        pattern: "(?i)([a-z0-9_\\-.]+?)-(?=\\d)([a-z0-9_.!+-]+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/repositories/link_sources/base.py#L57",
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
            "regex parse error:\n    (?i)([a-z0-9_\\-.]+?)-(?=\\d)([a-z0-9_.!+-]+)\n                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1749usize,
        id: "f3f61ad4c937d82e",
        pattern: "(?sm)^# USAGE AND OPTIONS\\n.+?(?=^# )",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/prepare_manpage.py#L87",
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
            "regex parse error:\n    (?sm)^# USAGE AND OPTIONS\\n.+?(?=^# )\n                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 15560usize,
        id: "0a55126aaed928c5",
        pattern: "(?ms)^### ([a-z][a-z0-9-]*(?: / [a-z][a-z0-9-]*)?)\\n(.*?)(?=^### |^## |\\Z)",
        engine: "Python re",
        url: "https://github.com/manaflow-ai/cmux/blob/4d2be9337e7789a88df86f5774873dcadd17c436/cmux-tui/scripts/check-spec-inventory.py#L1004",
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
            "regex parse error:\n    (?ms)^### ([a-z][a-z0-9-]*(?: / [a-z][a-z0-9-]*)?)\\n(.*?)(?=^### |^## |\\Z)\n                                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1659usize,
        id: "3bdc4a60b44790a9",
        pattern: "(?m)^###.+\\n+(?=#)",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/scripts/release.py#L158",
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
            "regex parse error:\n    (?m)^###.+\\n+(?=#)\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 1526usize,
        id: "11e3b45e1d68c9b3",
        pattern: "(?i)^(?=[MDCLXVI])M*(C[MD]|D?C{0,4})(X[CL]|L?X{0,4})(I[XV]|V?I{0,4})$",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/lang/la/lex_attrs.py#L6",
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
            "regex parse error:\n    (?i)^(?=[MDCLXVI])M*(C[MD]|D?C{0,4})(X[CL]|L?X{0,4})(I[XV]|V?I{0,4})$\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 2321usize,
        id: "d741edb06dd83f60",
        pattern: "([0-9A-Za-z])_(?=[0-9A-Z])",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/alias_generators.py#L22",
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
            "regex parse error:\n    ([0-9A-Za-z])_(?=[0-9A-Z])\n                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 2555usize,
        id: "578983a7d7caecc7",
        pattern: "([a-zA-Z][^\\t\\n\\r\\f />]*)(?:[\\t\\n\\r\\f ]|/(?!>))*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L44",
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
            "regex parse error:\n    ([a-zA-Z][^\\t\\n\\r\\f />]*)(?:[\\t\\n\\r\\f ]|/(?!>))*\n                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_1038773072f1fcaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1038773072F1FCAA,
        GROUP_NAME,
        "count_python_p_fill_p_align_1038773072f1fcaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::space_run(args = (8usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::alternating(args = (10usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1038773072f1fcaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1038773072f1fcaa)]
    fn native_1038773072f1fcaa(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1038773072f1fcaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8afea9ec559a6c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8AFEA9EC559A6C7C,
        GROUP_NAME,
        "count_python_n_n_n_n_8afea9ec559a6c7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8afea9ec559a6c7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8afea9ec559a6c7c)]
    fn native_8afea9ec559a6c7c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8afea9ec559a6c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f7812cc4881d316(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F7812CC4881D316,
        GROUP_NAME,
        "count_python_a_s_optional_whitespace_1f7812cc4881d316"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f7812cc4881d316)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f7812cc4881d316)]
    fn native_1f7812cc4881d316(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f7812cc4881d316"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c2f4ada5d727a26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C2F4ADA5D727A26,
        GROUP_NAME,
        "count_python_pattern_7c2f4ada5d727a26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c2f4ada5d727a26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c2f4ada5d727a26)]
    fn native_7c2f4ada5d727a26(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c2f4ada5d727a26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee4e262c1b0cd59a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE4E262C1B0CD59A,
        GROUP_NAME,
        "count_python_a_numeric_string_consists_ee4e262c1b0cd59a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee4e262c1b0cd59a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee4e262c1b0cd59a)]
    fn native_ee4e262c1b0cd59a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee4e262c1b0cd59a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b5e436f3cef952a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B5E436F3CEF952A,
        GROUP_NAME,
        "count_python_at_0x_0_9a_8b5e436f3cef952a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b5e436f3cef952a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b5e436f3cef952a)]
    fn native_8b5e436f3cef952a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b5e436f3cef952a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10337ef432571f2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10337EF432571F2A,
        GROUP_NAME,
        "count_python_ai_assistance_disclosure_n_10337ef432571f2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10337ef432571f2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10337ef432571f2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10337ef432571f2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10337ef432571f2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10337ef432571f2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10337ef432571f2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10337ef432571f2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10337ef432571f2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_10337ef432571f2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10337ef432571f2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_10337ef432571f2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10337ef432571f2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10337ef432571f2a)]
    fn native_10337ef432571f2a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10337ef432571f2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50374320b2f2160a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50374320B2F2160A,
        GROUP_NAME,
        "count_python_trac_ticket_number_n_50374320b2f2160a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50374320b2f2160a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50374320b2f2160a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50374320b2f2160a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50374320b2f2160a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50374320b2f2160a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50374320b2f2160a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50374320b2f2160a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50374320b2f2160a)]
    #[bench::space_run(args = (8usize), setup = setup_native_50374320b2f2160a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50374320b2f2160a)]
    #[bench::alternating(args = (10usize), setup = setup_native_50374320b2f2160a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50374320b2f2160a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50374320b2f2160a)]
    fn native_50374320b2f2160a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50374320b2f2160a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfb346b2fb0aa086(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFB346B2FB0AA086,
        GROUP_NAME,
        "count_python_branch_description_t_r_bfb346b2fb0aa086"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfb346b2fb0aa086)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfb346b2fb0aa086)]
    fn native_bfb346b2fb0aa086(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfb346b2fb0aa086"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f43b0c177786324a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F43B0C177786324A,
        GROUP_NAME,
        "count_python_checklist_t_r_n_f43b0c177786324a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f43b0c177786324a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f43b0c177786324a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f43b0c177786324a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f43b0c177786324a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f43b0c177786324a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f43b0c177786324a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f43b0c177786324a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f43b0c177786324a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f43b0c177786324a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f43b0c177786324a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f43b0c177786324a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f43b0c177786324a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f43b0c177786324a)]
    fn native_f43b0c177786324a(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f43b0c177786324a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47919ff272545e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47919FF272545E9B,
        GROUP_NAME,
        "count_python_0_9a_fa_f_47919ff272545e9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47919ff272545e9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47919ff272545e9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47919ff272545e9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47919ff272545e9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47919ff272545e9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47919ff272545e9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47919ff272545e9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47919ff272545e9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_47919ff272545e9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47919ff272545e9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_47919ff272545e9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47919ff272545e9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47919ff272545e9b)]
    fn native_47919ff272545e9b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47919ff272545e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7b4d8c748b24397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7B4D8C748B24397,
        GROUP_NAME,
        "count_python_s_t_re_ve_f7b4d8c748b24397"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7b4d8c748b24397)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7b4d8c748b24397)]
    fn native_f7b4d8c748b24397(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7b4d8c748b24397"
        );
        std::hint::black_box(result)
    }
    fn setup_native_797b7b53d8a619ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_797B7B53D8A619AD,
        GROUP_NAME,
        "count_python_activity_log_n_z_797b7b53d8a619ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_797b7b53d8a619ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_797b7b53d8a619ad)]
    fn native_797b7b53d8a619ad(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_797b7b53d8a619ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6e3b03ba5b04261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6E3B03BA5B04261,
        GROUP_NAME,
        "count_python_0_2_d_w_b6e3b03ba5b04261"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6e3b03ba5b04261)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6e3b03ba5b04261)]
    fn native_b6e3b03ba5b04261(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6e3b03ba5b04261"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b70db977556d4fe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B70DB977556D4FE6,
        GROUP_NAME,
        "count_python_u4e00_u9fff_1_12_b70db977556d4fe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b70db977556d4fe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b70db977556d4fe6)]
    fn native_b70db977556d4fe6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b70db977556d4fe6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10282aca53a98892(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_10282ACA53A98892, GROUP_NAME, "count_python_w_10282aca53a98892")]
    #[bench::empty(args = (0usize), setup = setup_native_10282aca53a98892)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10282aca53a98892)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10282aca53a98892)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10282aca53a98892)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10282aca53a98892)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10282aca53a98892)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10282aca53a98892)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10282aca53a98892)]
    #[bench::space_run(args = (8usize), setup = setup_native_10282aca53a98892)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10282aca53a98892)]
    #[bench::alternating(args = (10usize), setup = setup_native_10282aca53a98892)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10282aca53a98892)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10282aca53a98892)]
    fn native_10282aca53a98892(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10282aca53a98892"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b120850630c3a941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B120850630C3A941,
        GROUP_NAME,
        "count_python_d_d_b120850630c3a941"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b120850630c3a941)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b120850630c3a941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b120850630c3a941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b120850630c3a941)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b120850630c3a941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b120850630c3a941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b120850630c3a941)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b120850630c3a941)]
    #[bench::space_run(args = (8usize), setup = setup_native_b120850630c3a941)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b120850630c3a941)]
    #[bench::alternating(args = (10usize), setup = setup_native_b120850630c3a941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b120850630c3a941)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b120850630c3a941)]
    fn native_b120850630c3a941(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b120850630c3a941"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66ab7249b4335728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66AB7249B4335728,
        GROUP_NAME,
        "count_python_a_z_66ab7249b4335728"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66ab7249b4335728)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66ab7249b4335728)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66ab7249b4335728)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66ab7249b4335728)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66ab7249b4335728)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66ab7249b4335728)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66ab7249b4335728)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66ab7249b4335728)]
    #[bench::space_run(args = (8usize), setup = setup_native_66ab7249b4335728)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66ab7249b4335728)]
    #[bench::alternating(args = (10usize), setup = setup_native_66ab7249b4335728)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66ab7249b4335728)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66ab7249b4335728)]
    fn native_66ab7249b4335728(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66ab7249b4335728"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c86ce40b417d004(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C86CE40B417D004,
        GROUP_NAME,
        "count_python_p_ipv4_d_1_3c86ce40b417d004"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c86ce40b417d004)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c86ce40b417d004)]
    fn native_3c86ce40b417d004(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c86ce40b417d004"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d01021f6568d9cf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D01021F6568D9CF3,
        GROUP_NAME,
        "count_python_p_kwname_a_za_d01021f6568d9cf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::space_run(args = (8usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::alternating(args = (10usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d01021f6568d9cf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d01021f6568d9cf3)]
    fn native_d01021f6568d9cf3(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d01021f6568d9cf3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f3d5acd2029c1fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F3D5ACD2029C1FB,
        GROUP_NAME,
        "count_python_n_r_t_000_8f3d5acd2029c1fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f3d5acd2029c1fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f3d5acd2029c1fb)]
    fn native_8f3d5acd2029c1fb(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f3d5acd2029c1fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c5b340bd25dc62c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C5B340BD25DC62C,
        GROUP_NAME,
        "count_python_x_s_4_p_7c5b340bd25dc62c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c5b340bd25dc62c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c5b340bd25dc62c)]
    fn native_7c5b340bd25dc62c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c5b340bd25dc62c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19a22c51d97daf94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_19A22C51D97DAF94,
        GROUP_NAME,
        "count_python_x_s_19a22c51d97daf94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::space_run(args = (8usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::alternating(args = (10usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19a22c51d97daf94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19a22c51d97daf94)]
    fn native_19a22c51d97daf94(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19a22c51d97daf94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af756f99503345d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF756F99503345D2,
        GROUP_NAME,
        "count_python_x_p_name_s_af756f99503345d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af756f99503345d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af756f99503345d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af756f99503345d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af756f99503345d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af756f99503345d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af756f99503345d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af756f99503345d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af756f99503345d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_af756f99503345d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af756f99503345d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_af756f99503345d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af756f99503345d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af756f99503345d2)]
    fn native_af756f99503345d2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af756f99503345d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01924c78ddc0b335(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01924C78DDC0B335,
        GROUP_NAME,
        "count_python_m_ext_x_media_01924c78ddc0b335"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::space_run(args = (8usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::alternating(args = (10usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01924c78ddc0b335)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01924c78ddc0b335)]
    fn native_01924c78ddc0b335(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01924c78ddc0b335"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d57f711a2db624f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D57F711A2DB624F,
        GROUP_NAME,
        "count_python_i_a_z0_9_6d57f711a2db624f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d57f711a2db624f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d57f711a2db624f)]
    fn native_6d57f711a2db624f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d57f711a2db624f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3f61ad4c937d82e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3F61AD4C937D82E,
        GROUP_NAME,
        "count_python_sm_usage_and_options_f3f61ad4c937d82e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3f61ad4c937d82e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3f61ad4c937d82e)]
    fn native_f3f61ad4c937d82e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3f61ad4c937d82e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a55126aaed928c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A55126AAED928C5,
        GROUP_NAME,
        "count_python_ms_a_z_a_0a55126aaed928c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a55126aaed928c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a55126aaed928c5)]
    fn native_0a55126aaed928c5(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a55126aaed928c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3bdc4a60b44790a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BDC4A60B44790A9,
        GROUP_NAME,
        "count_python_m_n_3bdc4a60b44790a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3bdc4a60b44790a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3bdc4a60b44790a9)]
    fn native_3bdc4a60b44790a9(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3bdc4a60b44790a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11e3b45e1d68c9b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11E3B45E1D68C9B3,
        GROUP_NAME,
        "count_python_i_mdclxvi_m_c_11e3b45e1d68c9b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11e3b45e1d68c9b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11e3b45e1d68c9b3)]
    fn native_11e3b45e1d68c9b3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11e3b45e1d68c9b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d741edb06dd83f60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D741EDB06DD83F60,
        GROUP_NAME,
        "count_python_0_9a_za_z_d741edb06dd83f60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::space_run(args = (8usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::alternating(args = (10usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d741edb06dd83f60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d741edb06dd83f60)]
    fn native_d741edb06dd83f60(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d741edb06dd83f60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_578983a7d7caecc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_578983A7D7CAECC7,
        GROUP_NAME,
        "count_python_a_za_z_t_578983a7d7caecc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_578983a7d7caecc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_578983a7d7caecc7)]
    fn native_578983a7d7caecc7(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_578983a7d7caecc7"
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
                criterion::BenchmarkId::new(NATIVE_1038773072F1FCAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1038773072f1fcaa(regime);
                    bencher.iter(|| native_1038773072f1fcaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8AFEA9EC559A6C7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8afea9ec559a6c7c(regime);
                    bencher.iter(|| native_8afea9ec559a6c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F7812CC4881D316.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f7812cc4881d316(regime);
                    bencher.iter(|| native_1f7812cc4881d316(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C2F4ADA5D727A26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c2f4ada5d727a26(regime);
                    bencher.iter(|| native_7c2f4ada5d727a26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE4E262C1B0CD59A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee4e262c1b0cd59a(regime);
                    bencher.iter(|| native_ee4e262c1b0cd59a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B5E436F3CEF952A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b5e436f3cef952a(regime);
                    bencher.iter(|| native_8b5e436f3cef952a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10337EF432571F2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10337ef432571f2a(regime);
                    bencher.iter(|| native_10337ef432571f2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50374320B2F2160A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50374320b2f2160a(regime);
                    bencher.iter(|| native_50374320b2f2160a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFB346B2FB0AA086.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfb346b2fb0aa086(regime);
                    bencher.iter(|| native_bfb346b2fb0aa086(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F43B0C177786324A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f43b0c177786324a(regime);
                    bencher.iter(|| native_f43b0c177786324a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47919FF272545E9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47919ff272545e9b(regime);
                    bencher.iter(|| native_47919ff272545e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7B4D8C748B24397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7b4d8c748b24397(regime);
                    bencher.iter(|| native_f7b4d8c748b24397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_797B7B53D8A619AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_797b7b53d8a619ad(regime);
                    bencher.iter(|| native_797b7b53d8a619ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6E3B03BA5B04261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6e3b03ba5b04261(regime);
                    bencher.iter(|| native_b6e3b03ba5b04261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B70DB977556D4FE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b70db977556d4fe6(regime);
                    bencher.iter(|| native_b70db977556d4fe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10282ACA53A98892.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10282aca53a98892(regime);
                    bencher.iter(|| native_10282aca53a98892(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B120850630C3A941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b120850630c3a941(regime);
                    bencher.iter(|| native_b120850630c3a941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66AB7249B4335728.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66ab7249b4335728(regime);
                    bencher.iter(|| native_66ab7249b4335728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C86CE40B417D004.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c86ce40b417d004(regime);
                    bencher.iter(|| native_3c86ce40b417d004(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D01021F6568D9CF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d01021f6568d9cf3(regime);
                    bencher.iter(|| native_d01021f6568d9cf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F3D5ACD2029C1FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f3d5acd2029c1fb(regime);
                    bencher.iter(|| native_8f3d5acd2029c1fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C5B340BD25DC62C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c5b340bd25dc62c(regime);
                    bencher.iter(|| native_7c5b340bd25dc62c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19A22C51D97DAF94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19a22c51d97daf94(regime);
                    bencher.iter(|| native_19a22c51d97daf94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF756F99503345D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af756f99503345d2(regime);
                    bencher.iter(|| native_af756f99503345d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01924C78DDC0B335.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01924c78ddc0b335(regime);
                    bencher.iter(|| native_01924c78ddc0b335(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D57F711A2DB624F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d57f711a2db624f(regime);
                    bencher.iter(|| native_6d57f711a2db624f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3F61AD4C937D82E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3f61ad4c937d82e(regime);
                    bencher.iter(|| native_f3f61ad4c937d82e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A55126AAED928C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a55126aaed928c5(regime);
                    bencher.iter(|| native_0a55126aaed928c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BDC4A60B44790A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3bdc4a60b44790a9(regime);
                    bencher.iter(|| native_3bdc4a60b44790a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11E3B45E1D68C9B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11e3b45e1d68c9b3(regime);
                    bencher.iter(|| native_11e3b45e1d68c9b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D741EDB06DD83F60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d741edb06dd83f60(regime);
                    bencher.iter(|| native_d741edb06dd83f60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_578983A7D7CAECC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_578983a7d7caecc7(regime);
                    bencher.iter(|| native_578983a7d7caecc7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1038773072F1FCAA , NATIVE_8AFEA9EC559A6C7C , NATIVE_1F7812CC4881D316 , NATIVE_7C2F4ADA5D727A26 , NATIVE_EE4E262C1B0CD59A , NATIVE_8B5E436F3CEF952A , NATIVE_10337EF432571F2A , NATIVE_50374320B2F2160A , NATIVE_BFB346B2FB0AA086 , NATIVE_F43B0C177786324A , NATIVE_47919FF272545E9B , NATIVE_F7B4D8C748B24397 , NATIVE_797B7B53D8A619AD , NATIVE_B6E3B03BA5B04261 , NATIVE_B70DB977556D4FE6 , NATIVE_10282ACA53A98892 , NATIVE_B120850630C3A941 , NATIVE_66AB7249B4335728 , NATIVE_3C86CE40B417D004 , NATIVE_D01021F6568D9CF3 , NATIVE_8F3D5ACD2029C1FB , NATIVE_7C5B340BD25DC62C , NATIVE_19A22C51D97DAF94 , NATIVE_AF756F99503345D2 , NATIVE_01924C78DDC0B335 , NATIVE_6D57F711A2DB624F , NATIVE_F3F61AD4C937D82E , NATIVE_0A55126AAED928C5 , NATIVE_3BDC4A60B44790A9 , NATIVE_11E3B45E1D68C9B3 , NATIVE_D741EDB06DD83F60 , NATIVE_578983A7D7CAECC7] , } , } ,);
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
