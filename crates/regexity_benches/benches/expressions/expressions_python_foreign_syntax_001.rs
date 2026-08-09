//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_foreign_syntax_001";
regexity::regex!(
    Native0,
    "\\A(@__f2py_PARENTHESIS_(\\w+)_\\d+@)\\Z",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "\\A([^?]+)[?]([^:]+)[:](.+)\\Z", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\\A(\\w[\\w\\d_]*)\\s*[=](.*)\\Z",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "\\A[+-]?[\\d.]+[-\\d+de.]*(_(?P<name>\\w+)|)\\Z",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "\\A[+-]?\\d+(_(?P<name>\\w+)|)\\Z",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "\\A[a-z]+[\\w$]*\\Z", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\A\\(.*\\)\\Z", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "\\A\\(.+?,.+?\\)\\Z", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "\\A\\\\(?P<index>\\d+)\\Z", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\A\\b\\w+\\b\\Z", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\A\\s*(?P<name>\\b\\w+\\b)\\s*((,(\\s*\\bonly\\b\\s*:|(?P<notonly>))\\s*(?P<list>.*))|)\\s*\\Z",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\A\\s*(?P<local>\\b\\w+\\b)\\s*=\\s*>\\s*(?P<use>\\b\\w+\\b)\\s*\\Z",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\A\\s*(\\w[\\w\\d]*)\\s*\\Z", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\A\\s*\\b(?P<name>.*?)\\b\\s*(\\((?P<dims>.*?)\\)|)\\s*\\Z",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\A\\w[\\w\\d_]*\\Z", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\0", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "\\033\\[[;?0-9]*[a-zA-Z]", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "\\n\\s*end\\s*(subroutine|function)\\b.*(\\n|\\Z)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "\\s*\n        (?:\n            (?:\n                # The identity operators allow for an escape hatch that will\n                # do an exact string match of the version you wish to install.\n                # This will not be parsed by PEP 440 and we cannot determine\n                # any semantic meaning from it. This operator is discouraged\n                # but included entirely as an escape hatch.\n                ===  # Only match for the identity operator\n                \\s*\n                [^\\s;)]*  # The arbitrary version can be just about anything,\n                          # we match everything except for whitespace, a\n                          # semi-colon for marker support, and a closing paren\n                          # since versions can be enclosed in them.\n            )\n            |\n            (?:\n                # The (non)equality operators allow for wild card and local\n                # versions to be specified so we have to define these two\n                # operators separately to enable that.\n                (?:==|!=)            # Only match for equals and not equals\n\n                \\s*\n                v?\n                (?:[0-9]+!)?          # epoch\n                [0-9]+(?:\\.[0-9]+)*   # release\n\n                # You cannot use a wild card and a pre-release, post-release, a dev or\n                # local version together so group them with a | and make them optional.\n                (?:\n                    \\.\\*  # Wild card syntax of .*\n                    |\n                    (?a:                                  # pre release\n                        [-_\\.]?\n                        (alpha|beta|preview|pre|a|b|c|rc)\n                        [-_\\.]?\n                        [0-9]*\n                    )?\n                    (?a:                                  # post release\n                        (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n                    )?\n                    (?a:[-_\\.]?dev[-_\\.]?[0-9]*)?         # dev release\n                    (?a:\\+[a-z0-9]+(?:[-_\\.][a-z0-9]+)*)? # local\n                )?\n            )\n            |\n            (?:\n                # The compatible operator requires at least two digits in the\n                # release segment.\n                (?:~=)               # Only match for the compatible operator\n\n                \\s*\n                v?\n                (?:[0-9]+!)?          # epoch\n                [0-9]+(?:\\.[0-9]+)+   # release  (We have a + instead of a *)\n                (?:                   # pre release\n                    [-_\\.]?\n                    (alpha|beta|preview|pre|a|b|c|rc)\n                    [-_\\.]?\n                    [0-9]*\n                )?\n                (?:                                   # post release\n                    (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n                )?\n                (?:[-_\\.]?dev[-_\\.]?[0-9]*)?          # dev release\n            )\n            |\n            (?:\n                # All other operators only allow a sub set of what the\n                # (non)equality operators do. Specifically they do not allow\n                # local versions to be specified nor do they allow the prefix\n                # matching wild cards.\n                (?:<=|>=|<|>)\n\n                \\s*\n                v?\n                (?:[0-9]+!)?          # epoch\n                [0-9]+(?:\\.[0-9]+)*   # release\n                (?a:                   # pre release\n                    [-_\\.]?\n                    (alpha|beta|preview|pre|a|b|c|rc)\n                    [-_\\.]?\n                    [0-9]*\n                )?\n                (?a:                                   # post release\n                    (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n                )?\n                (?a:[-_\\.]?dev[-_\\.]?[0-9]*)?          # dev release\n            )\n        )\n        \\s*",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "\\s*(?P<before>''')(?P<this>.*?)(?P<after>''')\\s*\\Z",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "\\s*(?P<this>(@\\(@.*?@\\)@|\\*[\\d*]+|\\*\\s*@\\(@.*?@\\)@|))(?P<after>.*)\\Z",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "\\s*(?P<scheme>(operator|assignment))@\\(@\\s*(?P<name>[^)]+)\\s*@\\)@\\s*\\Z",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "\\s*(?P<this>.*?)\\s*(\\(\\s*(?P<after>[a-z-, ]+)\\s*\\)\\s*|)\\Z",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\\s*(?P<name>\\b[\\w$]+\\b)\\s*@\\(@\\s*(?P<args>.*)\\s*@\\)@\\s*\\Z",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "\\s*(?P<name>\\b\\w+\\b)\\s*(?P<after>.*)\\s*\\Z",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "\\s*(\\((?P<lenkind>.*)\\)|\\*\\s*(?P<charlen>.*))\\s*\\Z",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "\\s*(\\(\\s*(kind\\s*=)?\\s*(?P<kind>.*)\\s*\\)|\\*\\s*(?P<kind2>.*?))\\s*\\Z",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "\\s*(kind\\s*=\\s*(?P<kind>.*?)\\s*(@,@\\s*len\\s*=\\s*(?P<len>.*)|)|(len\\s*=\\s*|)(?P<len2>.*?)\\s*(@,@\\s*(kind\\s*=\\s*|)(?P<kind2>.*)|(f2py_len\\s*=\\s*(?P<f2py_len>.*))|))\\s*\\Z",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\s+{(\\d+), \"(\\w+)\", (\\d+), (\\d+), states_(\\d+),$",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "\\s+{(\\d+), (\\d+)},$", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\s+{(\\d+), (0|\"\\w+\")},$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "\\s+{(\\d+), arcs_(\\d+)_(\\d+)},$",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7024usize,
        id: "1f37aef06f44cd79",
        pattern: "\\A(@__f2py_PARENTHESIS_(\\w+)_\\d+@)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L593",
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
            "regex parse error:\n    \\A(@__f2py_PARENTHESIS_(\\w+)_\\d+@)\\Z\n                                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 7035usize,
        id: "4d74a32f2629c884",
        pattern: "\\A([^?]+)[?]([^:]+)[:](.+)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1356",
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
            "regex parse error:\n    \\A([^?]+)[?]([^:]+)[:](.+)\\Z\n                              ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 7043usize,
        id: "35e5bcff431e56b5",
        pattern: "\\A(\\w[\\w\\d_]*)\\s*[=](.*)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1381",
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
            "regex parse error:\n    \\A(\\w[\\w\\d_]*)\\s*[=](.*)\\Z\n                            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 7097usize,
        id: "0fbe75e9af28246c",
        pattern: "\\A[+-]?[\\d.]+[-\\d+de.]*(_(?P<name>\\w+)|)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L3171",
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
            "regex parse error:\n    \\A[+-]?[\\d.]+[-\\d+de.]*(_(?P<name>\\w+)|)\\Z\n                                            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 7098usize,
        id: "aff6c6f19da6651b",
        pattern: "\\A[+-]?\\d+(_(?P<name>\\w+)|)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L3170",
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
            "regex parse error:\n    \\A[+-]?\\d+(_(?P<name>\\w+)|)\\Z\n                               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 7166usize,
        id: "d354392c6ae7d34c",
        pattern: "\\A[a-z]+[\\w$]*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2963",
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
            "regex parse error:\n    \\A[a-z]+[\\w$]*\\Z\n                  ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 7172usize,
        id: "bc06f0061899132f",
        pattern: "\\A\\(.*\\)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L3173",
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
            "regex parse error:\n    \\A\\(.*\\)\\Z\n            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7173usize,
        id: "73682cb25cef0b1f",
        pattern: "\\A\\(.+?,.+?\\)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L3169",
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
            "regex parse error:\n    \\A\\(.+?,.+?\\)\\Z\n                 ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7180usize,
        id: "a5975cb2a774723f",
        pattern: "\\A\\\\(?P<index>\\d+)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L103",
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
            "regex parse error:\n    \\A\\\\(?P<index>\\d+)\\Z\n                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7181usize,
        id: "294101964ab338fa",
        pattern: "\\A\\b\\w+\\b\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2280",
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
            "regex parse error:\n    \\A\\b\\w+\\b\\Z\n             ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 7192usize,
        id: "f7cb6119550252eb",
        pattern: "\\A\\s*(?P<name>\\b\\w+\\b)\\s*((,(\\s*\\bonly\\b\\s*:|(?P<notonly>))\\s*(?P<list>.*))|)\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1501",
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
            "regex parse error:\n    \\A\\s*(?P<name>\\b\\w+\\b)\\s*((,(\\s*\\bonly\\b\\s*:|(?P<notonly>))\\s*(?P<list>.*))|)\\s*\\Z\n                                                                                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7191usize,
        id: "207b19c2ca8b7aac",
        pattern: "\\A\\s*(?P<local>\\b\\w+\\b)\\s*=\\s*>\\s*(?P<use>\\b\\w+\\b)\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1518",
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
            "regex parse error:\n    \\A\\s*(?P<local>\\b\\w+\\b)\\s*=\\s*>\\s*(?P<use>\\b\\w+\\b)\\s*\\Z\n                                                         ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 7193usize,
        id: "82147f3844125e11",
        pattern: "\\A\\s*(\\w[\\w\\d]*)\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L128",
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
            "regex parse error:\n    \\A\\s*(\\w[\\w\\d]*)\\s*\\Z\n                       ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 7197usize,
        id: "7a802605dcb56e01",
        pattern: "\\A\\s*\\b(?P<name>.*?)\\b\\s*(\\((?P<dims>.*?)\\)|)\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2173",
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
            "regex parse error:\n    \\A\\s*\\b(?P<name>.*?)\\b\\s*(\\((?P<dims>.*?)\\)|)\\s*\\Z\n                                                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 7200usize,
        id: "993d2c6ca2885383",
        pattern: "\\A\\w[\\w\\d_]*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/symbolic.py#L1510",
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
            "regex parse error:\n    \\A\\w[\\w\\d_]*\\Z\n                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 15494usize,
        id: "09501007b5de1491",
        pattern: "\\0",
        engine: "Python re",
        url: "https://github.com/tinkerlev/Nuvai-Luai/blob/925b53e64f6bdb4bc81dde8bc1971ef303ec4200/backend/venv/Lib/site-packages/markdown_it/rules_core/normalize.py#L8",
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
            "regex parse error:\n    \\0\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 6911usize,
        id: "b70725621dba0106",
        pattern: "\\033\\[[;?0-9]*[a-zA-Z]",
        engine: "Python re",
        url: "https://github.com/tiangolo/typer/blob/407d924044759cf9687662cd9638e940664a70f9/typer/_click/_compat.py#L20",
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
            "regex parse error:\n    \\033\\[[;?0-9]*[a-zA-Z]\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 8095usize,
        id: "588e44113bdfb900",
        pattern: "\\n\\s*end\\s*(subroutine|function)\\b.*(\\n|\\Z)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L52",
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
            "regex parse error:\n    \\n\\s*end\\s*(subroutine|function)\\b.*(\\n|\\Z)\n                                            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 8154usize,
        id: "24bd56e45e37af2a",
        pattern: "\\s*\n        (?:\n            (?:\n                # The identity operators allow for an escape hatch that will\n                # do an exact string match of the version you wish to install.\n                # This will not be parsed by PEP 440 and we cannot determine\n                # any semantic meaning from it. This operator is discouraged\n                # but included entirely as an escape hatch.\n                ===  # Only match for the identity operator\n                \\s*\n                [^\\s;)]*  # The arbitrary version can be just about anything,\n                          # we match everything except for whitespace, a\n                          # semi-colon for marker support, and a closing paren\n                          # since versions can be enclosed in them.\n            )\n            |\n            (?:\n                # The (non)equality operators allow for wild card and local\n                # versions to be specified so we have to define these two\n                # operators separately to enable that.\n                (?:==|!=)            # Only match for equals and not equals\n\n                \\s*\n                v?\n                (?:[0-9]+!)?          # epoch\n                [0-9]+(?:\\.[0-9]+)*   # release\n\n                # You cannot use a wild card and a pre-release, post-release, a dev or\n                # local version together so group them with a | and make them optional.\n                (?:\n                    \\.\\*  # Wild card syntax of .*\n                    |\n                    (?a:                                  # pre release\n                        [-_\\.]?\n                        (alpha|beta|preview|pre|a|b|c|rc)\n                        [-_\\.]?\n                        [0-9]*\n                    )?\n                    (?a:                                  # post release\n                        (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n                    )?\n                    (?a:[-_\\.]?dev[-_\\.]?[0-9]*)?         # dev release\n                    (?a:\\+[a-z0-9]+(?:[-_\\.][a-z0-9]+)*)? # local\n                )?\n            )\n            |\n            (?:\n                # The compatible operator requires at least two digits in the\n                # release segment.\n                (?:~=)               # Only match for the compatible operator\n\n                \\s*\n                v?\n                (?:[0-9]+!)?          # epoch\n                [0-9]+(?:\\.[0-9]+)+   # release  (We have a + instead of a *)\n                (?:                   # pre release\n                    [-_\\.]?\n                    (alpha|beta|preview|pre|a|b|c|rc)\n                    [-_\\.]?\n                    [0-9]*\n                )?\n                (?:                                   # post release\n                    (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n                )?\n                (?:[-_\\.]?dev[-_\\.]?[0-9]*)?          # dev release\n            )\n            |\n            (?:\n                # All other operators only allow a sub set of what the\n                # (non)equality operators do. Specifically they do not allow\n                # local versions to be specified nor do they allow the prefix\n                # matching wild cards.\n                (?:<=|>=|<|>)\n\n                \\s*\n                v?\n                (?:[0-9]+!)?          # epoch\n                [0-9]+(?:\\.[0-9]+)*   # release\n                (?a:                   # pre release\n                    [-_\\.]?\n                    (alpha|beta|preview|pre|a|b|c|rc)\n                    [-_\\.]?\n                    [0-9]*\n                )?\n                (?a:                                   # post release\n                    (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n                )?\n                (?a:[-_\\.]?dev[-_\\.]?[0-9]*)?          # dev release\n            )\n        )\n        \\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/specifiers.py#L339",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: \\s*\n 2:         (?:\n 3:             (?:\n 4:                 # The identity operators allow for an escape hatch that will\n 5:                 # do an exact string match of the version you wish to install.\n 6:                 # This will not be parsed by PEP 440 and we cannot determine\n 7:                 # any semantic meaning from it. This operator is discouraged\n 8:                 # but included entirely as an escape hatch.\n 9:                 ===  # Only match for the identity operator\n10:                 \\s*\n11:                 [^\\s;)]*  # The arbitrary version can be just about anything,\n12:                           # we match everything except for whitespace, a\n13:                           # semi-colon for marker support, and a closing paren\n14:                           # since versions can be enclosed in them.\n15:             )\n16:             |\n17:             (?:\n18:                 # The (non)equality operators allow for wild card and local\n19:                 # versions to be specified so we have to define these two\n20:                 # operators separately to enable that.\n21:                 (?:==|!=)            # Only match for equals and not equals\n22: \n23:                 \\s*\n24:                 v?\n25:                 (?:[0-9]+!)?          # epoch\n26:                 [0-9]+(?:\\.[0-9]+)*   # release\n27: \n28:                 # You cannot use a wild card and a pre-release, post-release, a dev or\n29:                 # local version together so group them with a | and make them optional.\n30:                 (?:\n31:                     \\.\\*  # Wild card syntax of .*\n32:                     |\n33:                     (?a:                                  # pre release\n                          ^\n34:                         [-_\\.]?\n35:                         (alpha|beta|preview|pre|a|b|c|rc)\n36:                         [-_\\.]?\n37:                         [0-9]*\n38:                     )?\n39:                     (?a:                                  # post release\n40:                         (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n41:                     )?\n42:                     (?a:[-_\\.]?dev[-_\\.]?[0-9]*)?         # dev release\n43:                     (?a:\\+[a-z0-9]+(?:[-_\\.][a-z0-9]+)*)? # local\n44:                 )?\n45:             )\n46:             |\n47:             (?:\n48:                 # The compatible operator requires at least two digits in the\n49:                 # release segment.\n50:                 (?:~=)               # Only match for the compatible operator\n51: \n52:                 \\s*\n53:                 v?\n54:                 (?:[0-9]+!)?          # epoch\n55:                 [0-9]+(?:\\.[0-9]+)+   # release  (We have a + instead of a *)\n56:                 (?:                   # pre release\n57:                     [-_\\.]?\n58:                     (alpha|beta|preview|pre|a|b|c|rc)\n59:                     [-_\\.]?\n60:                     [0-9]*\n61:                 )?\n62:                 (?:                                   # post release\n63:                     (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n64:                 )?\n65:                 (?:[-_\\.]?dev[-_\\.]?[0-9]*)?          # dev release\n66:             )\n67:             |\n68:             (?:\n69:                 # All other operators only allow a sub set of what the\n70:                 # (non)equality operators do. Specifically they do not allow\n71:                 # local versions to be specified nor do they allow the prefix\n72:                 # matching wild cards.\n73:                 (?:<=|>=|<|>)\n74: \n75:                 \\s*\n76:                 v?\n77:                 (?:[0-9]+!)?          # epoch\n78:                 [0-9]+(?:\\.[0-9]+)*   # release\n79:                 (?a:                   # pre release\n80:                     [-_\\.]?\n81:                     (alpha|beta|preview|pre|a|b|c|rc)\n82:                     [-_\\.]?\n83:                     [0-9]*\n84:                 )?\n85:                 (?a:                                   # post release\n86:                     (?:-[0-9]+)|(?:[-_\\.]?(post|rev|r)[-_\\.]?[0-9]*)\n87:                 )?\n88:                 (?a:[-_\\.]?dev[-_\\.]?[0-9]*)?          # dev release\n89:             )\n90:         )\n91:         \\s*\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 8189usize,
        id: "5ae7294a38bbfe91",
        pattern: "\\s*(?P<before>''')(?P<this>.*?)(?P<after>''')\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L660",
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
            "regex parse error:\n    \\s*(?P<before>''')(?P<this>.*?)(?P<after>''')\\s*\\Z\n                                                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 8197usize,
        id: "709d07016ced165b",
        pattern: "\\s*(?P<this>(@\\(@.*?@\\)@|\\*[\\d*]+|\\*\\s*@\\(@.*?@\\)@|))(?P<after>.*)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L926",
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
            "regex parse error:\n    \\s*(?P<this>(@\\(@.*?@\\)@|\\*[\\d*]+|\\*\\s*@\\(@.*?@\\)@|))(?P<after>.*)\\Z\n                                                                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 8196usize,
        id: "8da52c027206b9ca",
        pattern: "\\s*(?P<scheme>(operator|assignment))@\\(@\\s*(?P<name>[^)]+)\\s*@\\)@\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L933",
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
            "regex parse error:\n    \\s*(?P<scheme>(operator|assignment))@\\(@\\s*(?P<name>[^)]+)\\s*@\\)@\\s*\\Z\n                                                                        ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 8198usize,
        id: "b854877f8608a53f",
        pattern: "\\s*(?P<this>.*?)\\s*(\\(\\s*(?P<after>[a-z-, ]+)\\s*\\)\\s*|)\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1350",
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
            "regex parse error:\n    \\s*(?P<this>.*?)\\s*(\\(\\s*(?P<after>[a-z-, ]+)\\s*\\)\\s*|)\\Z\n                                                           ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 8193usize,
        id: "7635753604f89225",
        pattern: "\\s*(?P<name>\\b[\\w$]+\\b)\\s*@\\(@\\s*(?P<args>.*)\\s*@\\)@\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L936",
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
            "regex parse error:\n    \\s*(?P<name>\\b[\\w$]+\\b)\\s*@\\(@\\s*(?P<args>.*)\\s*@\\)@\\s*\\Z\n                                                           ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 8194usize,
        id: "af0e50be6b46ad53",
        pattern: "\\s*(?P<name>\\b\\w+\\b)\\s*(?P<after>.*)\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1593",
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
            "regex parse error:\n    \\s*(?P<name>\\b\\w+\\b)\\s*(?P<after>.*)\\s*\\Z\n                                           ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 8208usize,
        id: "54322b2b681d03dc",
        pattern: "\\s*(\\((?P<lenkind>.*)\\)|\\*\\s*(?P<charlen>.*))\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1596",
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
            "regex parse error:\n    \\s*(\\((?P<lenkind>.*)\\)|\\*\\s*(?P<charlen>.*))\\s*\\Z\n                                                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 8209usize,
        id: "b00bfbe8fc68215a",
        pattern: "\\s*(\\(\\s*(kind\\s*=)?\\s*(?P<kind>.*)\\s*\\)|\\*\\s*(?P<kind2>.*?))\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1594",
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
            "regex parse error:\n    \\s*(\\(\\s*(kind\\s*=)?\\s*(?P<kind>.*)\\s*\\)|\\*\\s*(?P<kind2>.*?))\\s*\\Z\n                                                                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 8214usize,
        id: "4a57ff821d51adb8",
        pattern: "\\s*(kind\\s*=\\s*(?P<kind>.*?)\\s*(@,@\\s*len\\s*=\\s*(?P<len>.*)|)|(len\\s*=\\s*|)(?P<len2>.*?)\\s*(@,@\\s*(kind\\s*=\\s*|)(?P<kind2>.*)|(f2py_len\\s*=\\s*(?P<f2py_len>.*))|))\\s*\\Z",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1598",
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
            "regex parse error:\n    \\s*(kind\\s*=\\s*(?P<kind>.*?)\\s*(@,@\\s*len\\s*=\\s*(?P<len>.*)|)|(len\\s*=\\s*|)(?P<len2>.*?)\\s*(@,@\\s*(kind\\s*=\\s*|)(?P<kind2>.*)|(f2py_len\\s*=\\s*(?P<f2py_len>.*))|))\\s*\\Z\n                                                                                                                                                                         ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 8329usize,
        id: "c42e14c37cfa06c0",
        pattern: "\\s+{(\\d+), \"(\\w+)\", (\\d+), (\\d+), states_(\\d+),$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L173",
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
            "regex parse error:\n    \\s+{(\\d+), \"(\\w+)\", (\\d+), (\\d+), states_(\\d+),$\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 8331usize,
        id: "e378d026637b4515",
        pattern: "\\s+{(\\d+), (\\d+)},$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L139",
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
            "regex parse error:\n    \\s+{(\\d+), (\\d+)},$\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 8330usize,
        id: "4cf97c05754a9b46",
        pattern: "\\s+{(\\d+), (0|\"\\w+\")},$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L205",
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
            "regex parse error:\n    \\s+{(\\d+), (0|\"\\w+\")},$\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 8332usize,
        id: "07f9c09a84cafa3e",
        pattern: "\\s+{(\\d+), arcs_(\\d+)_(\\d+)},$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/conv.py#L154",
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
            "regex parse error:\n    \\s+{(\\d+), arcs_(\\d+)_(\\d+)},$\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_1f37aef06f44cd79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F37AEF06F44CD79,
        GROUP_NAME,
        "count_python_a_f2py_parenthesis_w_1f37aef06f44cd79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f37aef06f44cd79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f37aef06f44cd79)]
    fn native_1f37aef06f44cd79(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f37aef06f44cd79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d74a32f2629c884(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D74A32F2629C884,
        GROUP_NAME,
        "count_python_a_z_4d74a32f2629c884"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d74a32f2629c884)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d74a32f2629c884)]
    fn native_4d74a32f2629c884(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d74a32f2629c884"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35e5bcff431e56b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35E5BCFF431E56B5,
        GROUP_NAME,
        "count_python_a_w_w_d_35e5bcff431e56b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35e5bcff431e56b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35e5bcff431e56b5)]
    fn native_35e5bcff431e56b5(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35e5bcff431e56b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fbe75e9af28246c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FBE75E9AF28246C,
        GROUP_NAME,
        "count_python_a_d_d_de_0fbe75e9af28246c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fbe75e9af28246c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fbe75e9af28246c)]
    fn native_0fbe75e9af28246c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fbe75e9af28246c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aff6c6f19da6651b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFF6C6F19DA6651B,
        GROUP_NAME,
        "count_python_a_d_p_name_aff6c6f19da6651b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::space_run(args = (8usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::alternating(args = (10usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aff6c6f19da6651b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aff6c6f19da6651b)]
    fn native_aff6c6f19da6651b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aff6c6f19da6651b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d354392c6ae7d34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D354392C6AE7D34C,
        GROUP_NAME,
        "count_python_a_a_z_w_d354392c6ae7d34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d354392c6ae7d34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d354392c6ae7d34c)]
    fn native_d354392c6ae7d34c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d354392c6ae7d34c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc06f0061899132f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC06F0061899132F,
        GROUP_NAME,
        "count_python_a_z_bc06f0061899132f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc06f0061899132f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc06f0061899132f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc06f0061899132f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc06f0061899132f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc06f0061899132f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc06f0061899132f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc06f0061899132f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc06f0061899132f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc06f0061899132f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc06f0061899132f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc06f0061899132f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc06f0061899132f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc06f0061899132f)]
    fn native_bc06f0061899132f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc06f0061899132f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73682cb25cef0b1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73682CB25CEF0B1F,
        GROUP_NAME,
        "count_python_a_z_73682cb25cef0b1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73682cb25cef0b1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73682cb25cef0b1f)]
    fn native_73682cb25cef0b1f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73682cb25cef0b1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5975cb2a774723f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5975CB2A774723F,
        GROUP_NAME,
        "count_python_a_p_index_d_a5975cb2a774723f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5975cb2a774723f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5975cb2a774723f)]
    fn native_a5975cb2a774723f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5975cb2a774723f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_294101964ab338fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_294101964AB338FA,
        GROUP_NAME,
        "count_python_a_b_w_b_294101964ab338fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_294101964ab338fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_294101964ab338fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_294101964ab338fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_294101964ab338fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_294101964ab338fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_294101964ab338fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_294101964ab338fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_294101964ab338fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_294101964ab338fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_294101964ab338fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_294101964ab338fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_294101964ab338fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_294101964ab338fa)]
    fn native_294101964ab338fa(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_294101964ab338fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7cb6119550252eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7CB6119550252EB,
        GROUP_NAME,
        "count_python_a_s_p_name_f7cb6119550252eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7cb6119550252eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7cb6119550252eb)]
    fn native_f7cb6119550252eb(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7cb6119550252eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_207b19c2ca8b7aac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_207B19C2CA8B7AAC,
        GROUP_NAME,
        "count_python_a_s_p_local_207b19c2ca8b7aac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::space_run(args = (8usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::alternating(args = (10usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_207b19c2ca8b7aac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_207b19c2ca8b7aac)]
    fn native_207b19c2ca8b7aac(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_207b19c2ca8b7aac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82147f3844125e11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82147F3844125E11,
        GROUP_NAME,
        "count_python_a_s_w_w_82147f3844125e11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82147f3844125e11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82147f3844125e11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82147f3844125e11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82147f3844125e11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82147f3844125e11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82147f3844125e11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82147f3844125e11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82147f3844125e11)]
    #[bench::space_run(args = (8usize), setup = setup_native_82147f3844125e11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82147f3844125e11)]
    #[bench::alternating(args = (10usize), setup = setup_native_82147f3844125e11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82147f3844125e11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82147f3844125e11)]
    fn native_82147f3844125e11(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82147f3844125e11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a802605dcb56e01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A802605DCB56E01,
        GROUP_NAME,
        "count_python_a_s_b_p_7a802605dcb56e01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a802605dcb56e01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a802605dcb56e01)]
    fn native_7a802605dcb56e01(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a802605dcb56e01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_993d2c6ca2885383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_993D2C6CA2885383,
        GROUP_NAME,
        "count_python_a_w_w_d_993d2c6ca2885383"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::zero_run(args = (7usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::space_run(args = (8usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::newline_run(args = (9usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::alternating(args = (10usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_993d2c6ca2885383)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_993d2c6ca2885383)]
    fn native_993d2c6ca2885383(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_993d2c6ca2885383"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09501007b5de1491(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_09501007B5DE1491, GROUP_NAME, "count_python_0_09501007b5de1491")]
    #[bench::empty(args = (0usize), setup = setup_native_09501007b5de1491)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09501007b5de1491)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09501007b5de1491)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09501007b5de1491)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09501007b5de1491)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09501007b5de1491)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09501007b5de1491)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09501007b5de1491)]
    #[bench::space_run(args = (8usize), setup = setup_native_09501007b5de1491)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09501007b5de1491)]
    #[bench::alternating(args = (10usize), setup = setup_native_09501007b5de1491)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09501007b5de1491)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09501007b5de1491)]
    fn native_09501007b5de1491(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09501007b5de1491"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b70725621dba0106(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B70725621DBA0106,
        GROUP_NAME,
        "count_python_033_0_9_a_b70725621dba0106"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b70725621dba0106)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b70725621dba0106)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b70725621dba0106)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b70725621dba0106)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b70725621dba0106)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b70725621dba0106)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b70725621dba0106)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b70725621dba0106)]
    #[bench::space_run(args = (8usize), setup = setup_native_b70725621dba0106)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b70725621dba0106)]
    #[bench::alternating(args = (10usize), setup = setup_native_b70725621dba0106)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b70725621dba0106)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b70725621dba0106)]
    fn native_b70725621dba0106(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b70725621dba0106"
        );
        std::hint::black_box(result)
    }
    fn setup_native_588e44113bdfb900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_588E44113BDFB900,
        GROUP_NAME,
        "count_python_n_s_end_s_588e44113bdfb900"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_588e44113bdfb900)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_588e44113bdfb900)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_588e44113bdfb900)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_588e44113bdfb900)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_588e44113bdfb900)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_588e44113bdfb900)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_588e44113bdfb900)]
    #[bench::zero_run(args = (7usize), setup = setup_native_588e44113bdfb900)]
    #[bench::space_run(args = (8usize), setup = setup_native_588e44113bdfb900)]
    #[bench::newline_run(args = (9usize), setup = setup_native_588e44113bdfb900)]
    #[bench::alternating(args = (10usize), setup = setup_native_588e44113bdfb900)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_588e44113bdfb900)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_588e44113bdfb900)]
    fn native_588e44113bdfb900(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_588e44113bdfb900"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24bd56e45e37af2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24BD56E45E37AF2A,
        GROUP_NAME,
        "count_python_s_the_identity_operators_24bd56e45e37af2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24bd56e45e37af2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24bd56e45e37af2a)]
    fn native_24bd56e45e37af2a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24bd56e45e37af2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ae7294a38bbfe91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AE7294A38BBFE91,
        GROUP_NAME,
        "count_python_s_p_before_p_5ae7294a38bbfe91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ae7294a38bbfe91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ae7294a38bbfe91)]
    fn native_5ae7294a38bbfe91(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ae7294a38bbfe91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_709d07016ced165b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_709D07016CED165B,
        GROUP_NAME,
        "count_python_s_p_this_d_709d07016ced165b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_709d07016ced165b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_709d07016ced165b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_709d07016ced165b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_709d07016ced165b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_709d07016ced165b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_709d07016ced165b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_709d07016ced165b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_709d07016ced165b)]
    #[bench::space_run(args = (8usize), setup = setup_native_709d07016ced165b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_709d07016ced165b)]
    #[bench::alternating(args = (10usize), setup = setup_native_709d07016ced165b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_709d07016ced165b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_709d07016ced165b)]
    fn native_709d07016ced165b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_709d07016ced165b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8da52c027206b9ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DA52C027206B9CA,
        GROUP_NAME,
        "count_python_s_p_scheme_operator_8da52c027206b9ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8da52c027206b9ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8da52c027206b9ca)]
    fn native_8da52c027206b9ca(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8da52c027206b9ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b854877f8608a53f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B854877F8608A53F,
        GROUP_NAME,
        "count_python_s_p_this_s_b854877f8608a53f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b854877f8608a53f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b854877f8608a53f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b854877f8608a53f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b854877f8608a53f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b854877f8608a53f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b854877f8608a53f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b854877f8608a53f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b854877f8608a53f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b854877f8608a53f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b854877f8608a53f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b854877f8608a53f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b854877f8608a53f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b854877f8608a53f)]
    fn native_b854877f8608a53f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b854877f8608a53f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7635753604f89225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7635753604F89225,
        GROUP_NAME,
        "count_python_s_p_name_b_7635753604f89225"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7635753604f89225)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7635753604f89225)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7635753604f89225)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7635753604f89225)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7635753604f89225)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7635753604f89225)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7635753604f89225)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7635753604f89225)]
    #[bench::space_run(args = (8usize), setup = setup_native_7635753604f89225)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7635753604f89225)]
    #[bench::alternating(args = (10usize), setup = setup_native_7635753604f89225)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7635753604f89225)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7635753604f89225)]
    fn native_7635753604f89225(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7635753604f89225"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af0e50be6b46ad53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF0E50BE6B46AD53,
        GROUP_NAME,
        "count_python_s_p_name_b_af0e50be6b46ad53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::space_run(args = (8usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::alternating(args = (10usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af0e50be6b46ad53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af0e50be6b46ad53)]
    fn native_af0e50be6b46ad53(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af0e50be6b46ad53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54322b2b681d03dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54322B2B681D03DC,
        GROUP_NAME,
        "count_python_s_p_lenkind_s_54322b2b681d03dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54322b2b681d03dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54322b2b681d03dc)]
    fn native_54322b2b681d03dc(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54322b2b681d03dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b00bfbe8fc68215a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B00BFBE8FC68215A,
        GROUP_NAME,
        "count_python_s_s_kind_s_b00bfbe8fc68215a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b00bfbe8fc68215a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b00bfbe8fc68215a)]
    fn native_b00bfbe8fc68215a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b00bfbe8fc68215a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a57ff821d51adb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A57FF821D51ADB8,
        GROUP_NAME,
        "count_python_s_kind_s_s_4a57ff821d51adb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a57ff821d51adb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a57ff821d51adb8)]
    fn native_4a57ff821d51adb8(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a57ff821d51adb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c42e14c37cfa06c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C42E14C37CFA06C0,
        GROUP_NAME,
        "count_python_s_d_w_d_c42e14c37cfa06c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c42e14c37cfa06c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c42e14c37cfa06c0)]
    fn native_c42e14c37cfa06c0(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c42e14c37cfa06c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e378d026637b4515(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E378D026637B4515,
        GROUP_NAME,
        "count_python_s_d_d_e378d026637b4515"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e378d026637b4515)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e378d026637b4515)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e378d026637b4515)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e378d026637b4515)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e378d026637b4515)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e378d026637b4515)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e378d026637b4515)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e378d026637b4515)]
    #[bench::space_run(args = (8usize), setup = setup_native_e378d026637b4515)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e378d026637b4515)]
    #[bench::alternating(args = (10usize), setup = setup_native_e378d026637b4515)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e378d026637b4515)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e378d026637b4515)]
    fn native_e378d026637b4515(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e378d026637b4515"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cf97c05754a9b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CF97C05754A9B46,
        GROUP_NAME,
        "count_python_s_d_0_w_4cf97c05754a9b46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cf97c05754a9b46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cf97c05754a9b46)]
    fn native_4cf97c05754a9b46(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cf97c05754a9b46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07f9c09a84cafa3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07F9C09A84CAFA3E,
        GROUP_NAME,
        "count_python_s_d_arcs_d_07f9c09a84cafa3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07f9c09a84cafa3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07f9c09a84cafa3e)]
    fn native_07f9c09a84cafa3e(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07f9c09a84cafa3e"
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
                criterion::BenchmarkId::new(NATIVE_1F37AEF06F44CD79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f37aef06f44cd79(regime);
                    bencher.iter(|| native_1f37aef06f44cd79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D74A32F2629C884.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d74a32f2629c884(regime);
                    bencher.iter(|| native_4d74a32f2629c884(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35E5BCFF431E56B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35e5bcff431e56b5(regime);
                    bencher.iter(|| native_35e5bcff431e56b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FBE75E9AF28246C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fbe75e9af28246c(regime);
                    bencher.iter(|| native_0fbe75e9af28246c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFF6C6F19DA6651B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aff6c6f19da6651b(regime);
                    bencher.iter(|| native_aff6c6f19da6651b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D354392C6AE7D34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d354392c6ae7d34c(regime);
                    bencher.iter(|| native_d354392c6ae7d34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC06F0061899132F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc06f0061899132f(regime);
                    bencher.iter(|| native_bc06f0061899132f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73682CB25CEF0B1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73682cb25cef0b1f(regime);
                    bencher.iter(|| native_73682cb25cef0b1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5975CB2A774723F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5975cb2a774723f(regime);
                    bencher.iter(|| native_a5975cb2a774723f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_294101964AB338FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_294101964ab338fa(regime);
                    bencher.iter(|| native_294101964ab338fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7CB6119550252EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7cb6119550252eb(regime);
                    bencher.iter(|| native_f7cb6119550252eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_207B19C2CA8B7AAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_207b19c2ca8b7aac(regime);
                    bencher.iter(|| native_207b19c2ca8b7aac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82147F3844125E11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82147f3844125e11(regime);
                    bencher.iter(|| native_82147f3844125e11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A802605DCB56E01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a802605dcb56e01(regime);
                    bencher.iter(|| native_7a802605dcb56e01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_993D2C6CA2885383.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_993d2c6ca2885383(regime);
                    bencher.iter(|| native_993d2c6ca2885383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09501007B5DE1491.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09501007b5de1491(regime);
                    bencher.iter(|| native_09501007b5de1491(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B70725621DBA0106.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b70725621dba0106(regime);
                    bencher.iter(|| native_b70725621dba0106(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_588E44113BDFB900.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_588e44113bdfb900(regime);
                    bencher.iter(|| native_588e44113bdfb900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24BD56E45E37AF2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24bd56e45e37af2a(regime);
                    bencher.iter(|| native_24bd56e45e37af2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AE7294A38BBFE91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ae7294a38bbfe91(regime);
                    bencher.iter(|| native_5ae7294a38bbfe91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_709D07016CED165B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_709d07016ced165b(regime);
                    bencher.iter(|| native_709d07016ced165b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DA52C027206B9CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8da52c027206b9ca(regime);
                    bencher.iter(|| native_8da52c027206b9ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B854877F8608A53F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b854877f8608a53f(regime);
                    bencher.iter(|| native_b854877f8608a53f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7635753604F89225.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7635753604f89225(regime);
                    bencher.iter(|| native_7635753604f89225(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF0E50BE6B46AD53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af0e50be6b46ad53(regime);
                    bencher.iter(|| native_af0e50be6b46ad53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54322B2B681D03DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54322b2b681d03dc(regime);
                    bencher.iter(|| native_54322b2b681d03dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B00BFBE8FC68215A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b00bfbe8fc68215a(regime);
                    bencher.iter(|| native_b00bfbe8fc68215a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A57FF821D51ADB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a57ff821d51adb8(regime);
                    bencher.iter(|| native_4a57ff821d51adb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C42E14C37CFA06C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c42e14c37cfa06c0(regime);
                    bencher.iter(|| native_c42e14c37cfa06c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E378D026637B4515.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e378d026637b4515(regime);
                    bencher.iter(|| native_e378d026637b4515(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CF97C05754A9B46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cf97c05754a9b46(regime);
                    bencher.iter(|| native_4cf97c05754a9b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07F9C09A84CAFA3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07f9c09a84cafa3e(regime);
                    bencher.iter(|| native_07f9c09a84cafa3e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1F37AEF06F44CD79 , NATIVE_4D74A32F2629C884 , NATIVE_35E5BCFF431E56B5 , NATIVE_0FBE75E9AF28246C , NATIVE_AFF6C6F19DA6651B , NATIVE_D354392C6AE7D34C , NATIVE_BC06F0061899132F , NATIVE_73682CB25CEF0B1F , NATIVE_A5975CB2A774723F , NATIVE_294101964AB338FA , NATIVE_F7CB6119550252EB , NATIVE_207B19C2CA8B7AAC , NATIVE_82147F3844125E11 , NATIVE_7A802605DCB56E01 , NATIVE_993D2C6CA2885383 , NATIVE_09501007B5DE1491 , NATIVE_B70725621DBA0106 , NATIVE_588E44113BDFB900 , NATIVE_24BD56E45E37AF2A , NATIVE_5AE7294A38BBFE91 , NATIVE_709D07016CED165B , NATIVE_8DA52C027206B9CA , NATIVE_B854877F8608A53F , NATIVE_7635753604F89225 , NATIVE_AF0E50BE6B46AD53 , NATIVE_54322B2B681D03DC , NATIVE_B00BFBE8FC68215A , NATIVE_4A57FF821D51ADB8 , NATIVE_C42E14C37CFA06C0 , NATIVE_E378D026637B4515 , NATIVE_4CF97C05754A9B46 , NATIVE_07F9C09A84CAFA3E] , } , } ,);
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
