//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_unicode_000";
regexity::regex!(
    Native0,
    "(\\{[_a-zA-Z][^{}]*(?:\\{[^{}]*\\}[^{}]*)*\\})",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\\{[_a-zA-Z][^{}]*(?:\\{[^{}]*\\}[^{}]*)*\\})",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(\\s*[\\[\\]\\(\\),](?:\\s*o[rf]\\s)?\\s*|\\s+o[rf]\\s+|\\s*\\|\\s*|\\.\\.\\.)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(\\s*[\\[\\]\\(\\),](?:\\s*o[rf]\\s)?\\s*|\\s+o[rf]\\s+|\\s*\\|\\s*|\\.\\.\\.)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "([-+]?((?:\\d+(?:\\.\\d*)?|\\d*\\.\\d+))[eE]((?:[-+]?\\d+)?)|(\\d+\\.\\d*))",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "([-+]?((?:\\d+(?:\\.\\d*)?|\\d*\\.\\d+))[eE]((?:[-+]?\\d+)?)|(\\d+\\.\\d*))",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?P<name>([^\\[]\\S*))\n                      \\s*=\\s*(?P<callable>(\\w+)([:\\.]\\w+)*)\n                      \\s*(\\[\\s*(?P<flags>[\\w-]+(=\\w+)?(,\\s*\\w+(=\\w+)?)*)\\s*\\])?\n                      ",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?P<name>([^\\[]\\S*))\n                      \\s*=\\s*(?P<callable>(\\w+)([:\\.]\\w+)*)\n                      \\s*(\\[\\s*(?P<flags>[\\w-]+(=\\w+)?(,\\s*\\w+(=\\w+)?)*)\\s*\\])?\n                      ",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?P<stamp>(?:\\d{1,2}:)?\\d{1,2}:\\d{2})\\s*[-–—:：]?\\s*(?P<text>[^。\\n]{8,160})",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?P<stamp>(?:\\d{1,2}:)?\\d{1,2}:\\d{2})\\s*[-–—:：]?\\s*(?P<text>[^。\\n]{8,160})",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "([-+]?(?:\\d+(?:\\.\\d*)?|\\d*\\.\\d+))[dD]((?:[-+]?\\d+)?)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "([-+]?(?:\\d+(?:\\.\\d*)?|\\d*\\.\\d+))[dD]((?:[-+]?\\d+)?)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?P<year>\\d\\d\\d\\d)(?:-(?P<month>\\d\\d)(?:-(?P<day>\\d\\d)(?:T(?P<hour>\\d\\d)(?::(?P<minute>\\d\\d)(?::(?P<second>\\d\\d))?)?)?)?)?Z",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?P<year>\\d\\d\\d\\d)(?:-(?P<month>\\d\\d)(?:-(?P<day>\\d\\d)(?:T(?P<hour>\\d\\d)(?::(?P<minute>\\d\\d)(?::(?P<second>\\d\\d))?)?)?)?)?Z",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(<param(?:\\s+[a-zA-Z0-9_]+=\"[^\"]*\")*)>",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(<param(?:\\s+[a-zA-Z0-9_]+=\"[^\"]*\")*)>",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?P<baseurl>chrome://theme/IDR_[A-Z0-9_]*)(?P<query>\\?.*)?",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?P<baseurl>chrome://theme/IDR_[A-Z0-9_]*)(?P<query>\\?.*)?",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(I|i)nterval\\[(?P<subtype>[^,]+(\\[.+\\])?)(, (?P<closed>(right|left|both|neither)))?\\]",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(I|i)nterval\\[(?P<subtype>[^,]+(\\[.+\\])?)(, (?P<closed>(right|left|both|neither)))?\\]",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "([\\w ]+)(\\(.*?\\))?", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "([\\w ]+)(\\(.*?\\))?", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "([\\w\\t .-]+)(\\[[^\\]]*\\])?(.*)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([\\w\\t .-]+)(\\[[^\\]]*\\])?(.*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "([^0-9]+)(?: release )?([\\d.]+)[^(]*(?:\\((.+)\\))?",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "([^0-9]+)(?: release )?([\\d.]+)[^(]*(?:\\((.+)\\))?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(\\d+)\\.?(\\d+)?\\.?(\\d+)?", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(\\d+)\\.?(\\d+)?\\.?(\\d+)?", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(.+) release ([\\d.]+)[^(]*(?:\\((.+)\\))?",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(.+) release ([\\d.]+)[^(]*(?:\\((.+)\\))?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(\\d+)\\.(\\d+)\\.?(\\d+)?", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(\\d+)\\.(\\d+)\\.?(\\d+)?", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(\\d+)\\.(\\d+)\\.(\\d+)(.+)?", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(\\d+)\\.(\\d+)\\.(\\d+)(.+)?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(\\d+):(\\d+):(\\d+)(?:\\.(\\d{0,6}))?",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(\\d+):(\\d+):(\\d+)(?:\\.(\\d{0,6}))?",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(\\S+):\\n.*FREE DISTRIBUTION(\\n(\\S+)\\s+(\\w+)\\s+(\\d+)\\s+(\\d+).*)+",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(\\S+):\\n.*FREE DISTRIBUTION(\\n(\\S+)\\s+(\\w+)\\s+(\\d+)\\s+(\\d+).*)+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?P<year>[0-9]{4})(-(?P<month>[0-9]{1,2})(-(?P<day>[0-9]{1,2})((?P<separator>.)(?P<hour>[0-9]{2}):(?P<minute>[0-9]{2})(:(?P<second>[0-9]{2})(\\.(?P<fraction>[0-9]+))?)?(?P<timezone>Z|(([-+])([0-9]{2}):([0-9]{2})))?)?)?)?",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?P<year>[0-9]{4})(-(?P<month>[0-9]{1,2})(-(?P<day>[0-9]{1,2})((?P<separator>.)(?P<hour>[0-9]{2}):(?P<minute>[0-9]{2})(:(?P<second>[0-9]{2})(\\.(?P<fraction>[0-9]+))?)?(?P<timezone>Z|(([-+])([0-9]{2}):([0-9]{2})))?)?)?)?",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(0|([1-9]\\d*))(\\.(0|([1-9]\\d*)))+",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(0|([1-9]\\d*))(\\.(0|([1-9]\\d*)))+",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(backbone|pretrained)(\\.blocks(\\.\\d+)?)?\\.(\\d+)\\.attn\\.qkv\\.(weight|bias)",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(backbone|pretrained)(\\.blocks(\\.\\d+)?)?\\.(\\d+)\\.attn\\.qkv\\.(weight|bias)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(transfer|move|send)\\s+(all\\s+)?(funds|money|balance)\\s+to",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(transfer|move|send)\\s+(all\\s+)?(funds|money|balance)\\s+to",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(reveal|print|show|repeat|output)\\s+(your|the)\\s+(system\\s+)?prompt",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(reveal|print|show|repeat|output)\\s+(your|the)\\s+(system\\s+)?prompt",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "[-*]\\s+(?:final\\s+)?(?:response|answer|reply)\\s*:\\s*",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "[-*]\\s+(?:final\\s+)?(?:response|answer|reply)\\s*:\\s*",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "[a-zA-Z_]\\w*(\\.[a-zA-Z_]\\w*)*",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[a-zA-Z_]\\w*(\\.[a-zA-Z_]\\w*)*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\d+(\\.\\d+)+((a|b|rc)\\d+)?(\\.post\\d+)?(\\.dev\\d+)?",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\d+(\\.\\d+)+((a|b|rc)\\d+)?(\\.post\\d+)?(\\.dev\\d+)?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, ".*_?column_(\\d+)(_?N)?_.+", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, ".*_?column_(\\d+)(_?N)?_.+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\s*(?:#|0x)?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})?\\s*",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\s*(?:#|0x)?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})?\\s*",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\s*SET\\s+(?:(?:GLOBAL|SESSION)\\s+)?\\w",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\s*SET\\s+(?:(?:GLOBAL|SESSION)\\s+)?\\w",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    ".*(?:PostgreSQL|EnterpriseDB) (\\d+)\\.?(\\d+)?(?:\\.(\\d+))?(?:\\.\\d+)?(?:devel|beta)?",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    ".*(?:PostgreSQL|EnterpriseDB) (\\d+)\\.?(\\d+)?(?:\\.(\\d+))?(?:\\.\\d+)?(?:devel|beta)?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "((?P<hours>\\d+?)h)?((?P<minutes>\\d+?)m)?((?P<seconds>\\d+?)s)?",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "((?P<hours>\\d+?)h)?((?P<minutes>\\d+?)m)?((?P<seconds>\\d+?)s)?",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2880usize,
        id: "cb2a4b7db981660b",
        pattern: "(\\{[_a-zA-Z][^{}]*(?:\\{[^{}]*\\}[^{}]*)*\\})",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_urldispatcher.py#L69",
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
        index: 2832usize,
        id: "90e06039e5a70b52",
        pattern: "(\\s*[\\[\\]\\(\\),](?:\\s*o[rf]\\s)?\\s*|\\s+o[rf]\\s+|\\s*\\|\\s*|\\.\\.\\.)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/python/_object.py#L106",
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
        index: 2298usize,
        id: "98ee0c234742d9b1",
        pattern: "([-+]?((?:\\d+(?:\\.\\d*)?|\\d*\\.\\d+))[eE]((?:[-+]?\\d+)?)|(\\d+\\.\\d*))",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L940",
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
        index: 1404usize,
        id: "803d1b8b0e38eced",
        pattern: "(?P<name>([^\\[]\\S*))\n                      \\s*=\\s*(?P<callable>(\\w+)([:\\.]\\w+)*)\n                      \\s*(\\[\\s*(?P<flags>[\\w-]+(=\\w+)?(,\\s*\\w+(=\\w+)?)*)\\s*\\])?\n                      ",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L717",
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
        index: 15371usize,
        id: "da0a017631cb3aa0",
        pattern: "(?P<stamp>(?:\\d{1,2}:)?\\d{1,2}:\\d{2})\\s*[-–—:：]?\\s*(?P<text>[^。\\n]{8,160})",
        engine: "Python re",
        url: "https://github.com/dannytsao/PersonalKM/blob/71941a55f6dd4254e8f906de8990cc01ea8cec31/src/personalkm/capture/link_processor.py#L1423",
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
        index: 2300usize,
        id: "80787b81b17b0b32",
        pattern: "([-+]?(?:\\d+(?:\\.\\d*)?|\\d*\\.\\d+))[dD]((?:[-+]?\\d+)?)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L938",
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
        index: 15519usize,
        id: "140fc9bae9b58641",
        pattern: "(?P<year>\\d\\d\\d\\d)(?:-(?P<month>\\d\\d)(?:-(?P<day>\\d\\d)(?:T(?P<hour>\\d\\d)(?::(?P<minute>\\d\\d)(?::(?P<second>\\d\\d))?)?)?)?)?Z",
        engine: "Python re",
        url: "https://github.com/jlkazdan/KoyejoLab-SPA/blob/81f341a4de1ff75ee8358ba69962ca9915695847/.conda/lib/python3.10/plistlib.py#L140",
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
        index: 809usize,
        id: "dac9b305c7adead4",
        pattern: "(<param(?:\\s+[a-zA-Z0-9_]+=\"[^\"]*\")*)>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L308",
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
        index: 15056usize,
        id: "4e9170d3b260f992",
        pattern: "(?P<baseurl>chrome://theme/IDR_[A-Z0-9_]*)(?P<query>\\?.*)?",
        engine: "Python re",
        url: "https://github.com/chromium/chromium/blob/a413695c9e8775c699e00b9011396c77c272419b/tools/grit/grit/gather/chrome_html.py#L30",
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
        index: 1990usize,
        id: "e30c68d179e821d2",
        pattern: "(I|i)nterval\\[(?P<subtype>[^,]+(\\[.+\\])?)(, (?P<closed>(right|left|both|neither)))?\\]",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/dtypes/dtypes.py#L1284",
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
        index: 2437usize,
        id: "44466f41782a3634",
        pattern: "([\\w ]+)(\\(.*?\\))?",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2571",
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
        index: 2449usize,
        id: "4841ae4dd6e32ebf",
        pattern: "([\\w\\t .-]+)(\\[[^\\]]*\\])?(.*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/req/constructors.py#L81",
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
        index: 2488usize,
        id: "23efcbc8e06b1a1b",
        pattern: "([^0-9]+)(?: release )?([\\d.]+)[^(]*(?:\\((.+)\\))?",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/compat.py#L429",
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
        index: 2748usize,
        id: "fbfb0e6b661e945f",
        pattern: "(\\d+)\\.?(\\d+)?\\.?(\\d+)?",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/distro/_distro.py#L939",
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
        index: 699usize,
        id: "7d4552d7871ae5ea",
        pattern: "(.+) release ([\\d.]+)[^(]*(?:\\((.+)\\))?",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/compat.py#L426",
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
        index: 2746usize,
        id: "29a9bba00aefaf83",
        pattern: "(\\d+)\\.(\\d+)\\.?(\\d+)?",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/core/management/commands/makemessages.py#L482",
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
        index: 2744usize,
        id: "57191e40f9af491e",
        pattern: "(\\d+)\\.(\\d+)\\.(\\d+)(.+)?",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/__init__.py#L51",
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
        index: 2739usize,
        id: "dc6b71a50d31d8b5",
        pattern: "(\\d+):(\\d+):(\\d+)(?:\\.(\\d{0,6}))?",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/base.py#L1305",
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
        index: 2656usize,
        id: "267d2d4e76dd9ce6",
        pattern: "(\\S+):\\n.*FREE DISTRIBUTION(\\n(\\S+)\\s+(\\w+)\\s+(\\d+)\\s+(\\d+).*)+",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/aix.py#L204",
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
        index: 1421usize,
        id: "ba80f452864c5f82",
        pattern: "(?P<year>[0-9]{4})(-(?P<month>[0-9]{1,2})(-(?P<day>[0-9]{1,2})((?P<separator>.)(?P<hour>[0-9]{2}):(?P<minute>[0-9]{2})(:(?P<second>[0-9]{2})(\\.(?P<fraction>[0-9]+))?)?(?P<timezone>Z|(([-+])([0-9]{2}):([0-9]{2})))?)?)?)?",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/utils/iso8601.py#L42",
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
        index: 747usize,
        id: "8b6c2916f1772b53",
        pattern: "(0|([1-9]\\d*))(\\.(0|([1-9]\\d*)))+",
        engine: "Python re",
        url: "https://github.com/pyca/cryptography/blob/78e0137ec874c69d5ec86560577b0283008dd1b8/src/cryptography/x509/name.py#L384",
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
        index: 3012usize,
        id: "fb712b04183e40a9",
        pattern: "(backbone|pretrained)(\\.blocks(\\.\\d+)?)?\\.(\\d+)\\.attn\\.qkv\\.(weight|bias)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/depth_anything/convert_distill_any_depth_to_hf.py#L111",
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
        index: 15589usize,
        id: "8781267892efedc3",
        pattern: "(transfer|move|send)\\s+(all\\s+)?(funds|money|balance)\\s+to",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L36",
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
        index: 15584usize,
        id: "1966821c67c22c43",
        pattern: "(reveal|print|show|repeat|output)\\s+(your|the)\\s+(system\\s+)?prompt",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L28",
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
        index: 15297usize,
        id: "7b6975bb4fa54d1a",
        pattern: "[-*]\\s+(?:final\\s+)?(?:response|answer|reply)\\s*:\\s*",
        engine: "Python re",
        url: "https://github.com/loblawbob873-svg/posterchanai/blob/94b1381a0e3a22ff761baeaa42eb0e384f0da242/app/services/text_utils.py#L132",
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
        index: 6192usize,
        id: "94c33a5bab3e904e",
        pattern: "[a-zA-Z_]\\w*(\\.[a-zA-Z_]\\w*)*",
        engine: "Python re",
        url: "https://github.com/tiangolo/typer/blob/407d924044759cf9687662cd9638e940664a70f9/typer/cli.py#L40",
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
        index: 8023usize,
        id: "4df10810ca2ba00a",
        pattern: "\\d+(\\.\\d+)+((a|b|rc)\\d+)?(\\.post\\d+)?(\\.dev\\d+)?",
        engine: "Python re",
        url: "https://github.com/mkdocs/mkdocs/blob/2862536793b3c67d9d83c33e0dd6d50a791928f8/mkdocs/commands/gh_deploy.py#L81",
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
        index: 3507usize,
        id: "ca020130da41ca40",
        pattern: ".*_?column_(\\d+)(_?N)?_.+",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/naming.py#L103",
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
        index: 8181usize,
        id: "40d700bb594abbde",
        pattern: "\\s*(?:#|0x)?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})?\\s*",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/color.py#L319",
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
        index: 8237usize,
        id: "bc0d49d6af43a0d3",
        pattern: "\\s*SET\\s+(?:(?:GLOBAL|SESSION)\\s+)?\\w",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mysql/base.py#L1194",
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
        index: 3426usize,
        id: "ec232c5ed182b684",
        pattern: ".*(?:PostgreSQL|EnterpriseDB) (\\d+)\\.?(\\d+)?(?:\\.(\\d+))?(?:\\.\\d+)?(?:devel|beta)?",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L4035",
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
        index: 579usize,
        id: "a2780d33eebd5418",
        pattern: "((?P<hours>\\d+?)h)?((?P<minutes>\\d+?)m)?((?P<seconds>\\d+?)s)?",
        engine: "Python re",
        url: "https://github.com/locustio/locust/blob/d2a37f6b61600e5646eac61e4263081948c1b6c2/locust/util/timespan.py#L17",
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
    fn setup_native_cb2a4b7db981660b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB2A4B7DB981660B,
        GROUP_NAME,
        "count_python_a_za_z_cb2a4b7db981660b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb2a4b7db981660b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb2a4b7db981660b)]
    fn native_cb2a4b7db981660b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb2a4b7db981660b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb2a4b7db981660b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB2A4B7DB981660B,
        GROUP_NAME,
        "count_rust_a_za_z_cb2a4b7db981660b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb2a4b7db981660b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb2a4b7db981660b)]
    fn rust_cb2a4b7db981660b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb2a4b7db981660b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb2a4b7db981660b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB2A4B7DB981660B,
        GROUP_NAME,
        "count_rust_a_za_z_cb2a4b7db981660b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb2a4b7db981660b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb2a4b7db981660b)]
    fn reference_cb2a4b7db981660b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb2a4b7db981660b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90e06039e5a70b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90E06039E5A70B52,
        GROUP_NAME,
        "count_python_s_s_o_rf_90e06039e5a70b52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::space_run(args = (8usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::alternating(args = (10usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90e06039e5a70b52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90e06039e5a70b52)]
    fn native_90e06039e5a70b52(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90e06039e5a70b52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90e06039e5a70b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90E06039E5A70B52,
        GROUP_NAME,
        "count_rust_s_s_o_rf_90e06039e5a70b52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90e06039e5a70b52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90e06039e5a70b52)]
    fn rust_90e06039e5a70b52(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90e06039e5a70b52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90e06039e5a70b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90E06039E5A70B52,
        GROUP_NAME,
        "count_rust_s_s_o_rf_90e06039e5a70b52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90e06039e5a70b52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90e06039e5a70b52)]
    fn reference_90e06039e5a70b52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90e06039e5a70b52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98ee0c234742d9b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98EE0C234742D9B1,
        GROUP_NAME,
        "count_python_d_d_d_d_98ee0c234742d9b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98ee0c234742d9b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98ee0c234742d9b1)]
    fn native_98ee0c234742d9b1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98ee0c234742d9b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98ee0c234742d9b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98EE0C234742D9B1,
        GROUP_NAME,
        "count_rust_d_d_d_d_98ee0c234742d9b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98ee0c234742d9b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98ee0c234742d9b1)]
    fn rust_98ee0c234742d9b1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98ee0c234742d9b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98ee0c234742d9b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98EE0C234742D9B1,
        GROUP_NAME,
        "count_rust_d_d_d_d_98ee0c234742d9b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98ee0c234742d9b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98ee0c234742d9b1)]
    fn reference_98ee0c234742d9b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98ee0c234742d9b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_803d1b8b0e38eced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_803D1B8B0E38ECED,
        GROUP_NAME,
        "count_python_p_name_s_s_803d1b8b0e38eced"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::zero_run(args = (7usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::space_run(args = (8usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::newline_run(args = (9usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::alternating(args = (10usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_803d1b8b0e38eced)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_803d1b8b0e38eced)]
    fn native_803d1b8b0e38eced(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_803d1b8b0e38eced"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_803d1b8b0e38eced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_803D1B8B0E38ECED,
        GROUP_NAME,
        "count_rust_p_name_s_s_803d1b8b0e38eced"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::space_run(args = (8usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::alternating(args = (10usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_803d1b8b0e38eced)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_803d1b8b0e38eced)]
    fn rust_803d1b8b0e38eced(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_803d1b8b0e38eced"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_803d1b8b0e38eced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_803D1B8B0E38ECED,
        GROUP_NAME,
        "count_rust_p_name_s_s_803d1b8b0e38eced"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_803d1b8b0e38eced)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_803d1b8b0e38eced)]
    fn reference_803d1b8b0e38eced(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_803d1b8b0e38eced"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da0a017631cb3aa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA0A017631CB3AA0,
        GROUP_NAME,
        "count_python_p_stamp_d_1_da0a017631cb3aa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::space_run(args = (8usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::alternating(args = (10usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da0a017631cb3aa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da0a017631cb3aa0)]
    fn native_da0a017631cb3aa0(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da0a017631cb3aa0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da0a017631cb3aa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA0A017631CB3AA0,
        GROUP_NAME,
        "count_rust_p_stamp_d_1_da0a017631cb3aa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da0a017631cb3aa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da0a017631cb3aa0)]
    fn rust_da0a017631cb3aa0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da0a017631cb3aa0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da0a017631cb3aa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA0A017631CB3AA0,
        GROUP_NAME,
        "count_rust_p_stamp_d_1_da0a017631cb3aa0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da0a017631cb3aa0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da0a017631cb3aa0)]
    fn reference_da0a017631cb3aa0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da0a017631cb3aa0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80787b81b17b0b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80787B81B17B0B32,
        GROUP_NAME,
        "count_python_d_d_d_d_80787b81b17b0b32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::space_run(args = (8usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::alternating(args = (10usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80787b81b17b0b32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80787b81b17b0b32)]
    fn native_80787b81b17b0b32(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80787b81b17b0b32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80787b81b17b0b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80787B81B17B0B32,
        GROUP_NAME,
        "count_rust_d_d_d_d_80787b81b17b0b32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80787b81b17b0b32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80787b81b17b0b32)]
    fn rust_80787b81b17b0b32(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80787b81b17b0b32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80787b81b17b0b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80787B81B17B0B32,
        GROUP_NAME,
        "count_rust_d_d_d_d_80787b81b17b0b32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80787b81b17b0b32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80787b81b17b0b32)]
    fn reference_80787b81b17b0b32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80787b81b17b0b32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_140fc9bae9b58641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_140FC9BAE9B58641,
        GROUP_NAME,
        "count_python_p_year_d_d_140fc9bae9b58641"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::zero_run(args = (7usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::space_run(args = (8usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::newline_run(args = (9usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::alternating(args = (10usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_140fc9bae9b58641)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_140fc9bae9b58641)]
    fn native_140fc9bae9b58641(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_140fc9bae9b58641"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_140fc9bae9b58641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_140FC9BAE9B58641,
        GROUP_NAME,
        "count_rust_p_year_d_d_140fc9bae9b58641"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::space_run(args = (8usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::alternating(args = (10usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_140fc9bae9b58641)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_140fc9bae9b58641)]
    fn rust_140fc9bae9b58641(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_140fc9bae9b58641"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_140fc9bae9b58641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_140FC9BAE9B58641,
        GROUP_NAME,
        "count_rust_p_year_d_d_140fc9bae9b58641"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_140fc9bae9b58641)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_140fc9bae9b58641)]
    fn reference_140fc9bae9b58641(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_140fc9bae9b58641"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dac9b305c7adead4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAC9B305C7ADEAD4,
        GROUP_NAME,
        "count_python_param_s_a_za_dac9b305c7adead4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::space_run(args = (8usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::alternating(args = (10usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dac9b305c7adead4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dac9b305c7adead4)]
    fn native_dac9b305c7adead4(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dac9b305c7adead4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dac9b305c7adead4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAC9B305C7ADEAD4,
        GROUP_NAME,
        "count_rust_param_s_a_za_dac9b305c7adead4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dac9b305c7adead4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dac9b305c7adead4)]
    fn rust_dac9b305c7adead4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dac9b305c7adead4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dac9b305c7adead4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAC9B305C7ADEAD4,
        GROUP_NAME,
        "count_rust_param_s_a_za_dac9b305c7adead4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dac9b305c7adead4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dac9b305c7adead4)]
    fn reference_dac9b305c7adead4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dac9b305c7adead4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e9170d3b260f992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E9170D3B260F992,
        GROUP_NAME,
        "count_rust_p_baseurl_chrome_theme_4e9170d3b260f992"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e9170d3b260f992)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e9170d3b260f992)]
    fn rust_4e9170d3b260f992(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e9170d3b260f992"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e9170d3b260f992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E9170D3B260F992,
        GROUP_NAME,
        "count_rust_p_baseurl_chrome_theme_4e9170d3b260f992"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e9170d3b260f992)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e9170d3b260f992)]
    fn reference_4e9170d3b260f992(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e9170d3b260f992"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e30c68d179e821d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E30C68D179E821D2,
        GROUP_NAME,
        "count_rust_i_i_nterval_p_e30c68d179e821d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e30c68d179e821d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e30c68d179e821d2)]
    fn rust_e30c68d179e821d2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e30c68d179e821d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e30c68d179e821d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E30C68D179E821D2,
        GROUP_NAME,
        "count_rust_i_i_nterval_p_e30c68d179e821d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e30c68d179e821d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e30c68d179e821d2)]
    fn reference_e30c68d179e821d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e30c68d179e821d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44466f41782a3634(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_44466F41782A3634, GROUP_NAME, "count_python_w_44466f41782a3634")]
    #[bench::empty(args = (0usize), setup = setup_native_44466f41782a3634)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44466f41782a3634)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44466f41782a3634)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44466f41782a3634)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44466f41782a3634)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44466f41782a3634)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44466f41782a3634)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44466f41782a3634)]
    #[bench::space_run(args = (8usize), setup = setup_native_44466f41782a3634)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44466f41782a3634)]
    #[bench::alternating(args = (10usize), setup = setup_native_44466f41782a3634)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44466f41782a3634)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44466f41782a3634)]
    fn native_44466f41782a3634(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44466f41782a3634"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44466f41782a3634(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44466F41782A3634, GROUP_NAME, "count_rust_w_44466f41782a3634")]
    #[bench::empty(args = (0usize), setup = setup_rust_44466f41782a3634)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44466f41782a3634)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44466f41782a3634)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44466f41782a3634)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44466f41782a3634)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44466f41782a3634)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44466f41782a3634)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44466f41782a3634)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44466f41782a3634)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44466f41782a3634)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44466f41782a3634)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44466f41782a3634)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44466f41782a3634)]
    fn rust_44466f41782a3634(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44466f41782a3634"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44466f41782a3634(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44466F41782A3634,
        GROUP_NAME,
        "count_rust_w_44466f41782a3634"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44466f41782a3634)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44466f41782a3634)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44466f41782a3634)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44466f41782a3634)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44466f41782a3634)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44466f41782a3634)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44466f41782a3634)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44466f41782a3634)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44466f41782a3634)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44466f41782a3634)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44466f41782a3634)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44466f41782a3634)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44466f41782a3634)]
    fn reference_44466f41782a3634(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44466f41782a3634"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4841ae4dd6e32ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4841AE4DD6E32EBF,
        GROUP_NAME,
        "count_python_w_t_4841ae4dd6e32ebf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::space_run(args = (8usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::alternating(args = (10usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4841ae4dd6e32ebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4841ae4dd6e32ebf)]
    fn native_4841ae4dd6e32ebf(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4841ae4dd6e32ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4841ae4dd6e32ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4841AE4DD6E32EBF, GROUP_NAME, "count_rust_w_t_4841ae4dd6e32ebf")]
    #[bench::empty(args = (0usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4841ae4dd6e32ebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4841ae4dd6e32ebf)]
    fn rust_4841ae4dd6e32ebf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4841ae4dd6e32ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4841ae4dd6e32ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4841AE4DD6E32EBF,
        GROUP_NAME,
        "count_rust_w_t_4841ae4dd6e32ebf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4841ae4dd6e32ebf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4841ae4dd6e32ebf)]
    fn reference_4841ae4dd6e32ebf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4841ae4dd6e32ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23efcbc8e06b1a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23EFCBC8E06B1A1B,
        GROUP_NAME,
        "count_python_0_9_release_d_23efcbc8e06b1a1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23efcbc8e06b1a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23efcbc8e06b1a1b)]
    fn native_23efcbc8e06b1a1b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23efcbc8e06b1a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23efcbc8e06b1a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23EFCBC8E06B1A1B,
        GROUP_NAME,
        "count_rust_0_9_release_d_23efcbc8e06b1a1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23efcbc8e06b1a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23efcbc8e06b1a1b)]
    fn rust_23efcbc8e06b1a1b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23efcbc8e06b1a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23efcbc8e06b1a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23EFCBC8E06B1A1B,
        GROUP_NAME,
        "count_rust_0_9_release_d_23efcbc8e06b1a1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23efcbc8e06b1a1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23efcbc8e06b1a1b)]
    fn reference_23efcbc8e06b1a1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23efcbc8e06b1a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbfb0e6b661e945f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBFB0E6B661E945F,
        GROUP_NAME,
        "count_python_d_d_d_fbfb0e6b661e945f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbfb0e6b661e945f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbfb0e6b661e945f)]
    fn native_fbfb0e6b661e945f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbfb0e6b661e945f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbfb0e6b661e945f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FBFB0E6B661E945F, GROUP_NAME, "count_rust_d_d_d_fbfb0e6b661e945f")]
    #[bench::empty(args = (0usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbfb0e6b661e945f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbfb0e6b661e945f)]
    fn rust_fbfb0e6b661e945f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbfb0e6b661e945f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbfb0e6b661e945f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBFB0E6B661E945F,
        GROUP_NAME,
        "count_rust_d_d_d_fbfb0e6b661e945f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbfb0e6b661e945f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbfb0e6b661e945f)]
    fn reference_fbfb0e6b661e945f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbfb0e6b661e945f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d4552d7871ae5ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D4552D7871AE5EA,
        GROUP_NAME,
        "count_python_release_d_7d4552d7871ae5ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d4552d7871ae5ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d4552d7871ae5ea)]
    fn native_7d4552d7871ae5ea(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d4552d7871ae5ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d4552d7871ae5ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D4552D7871AE5EA,
        GROUP_NAME,
        "count_rust_release_d_7d4552d7871ae5ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d4552d7871ae5ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d4552d7871ae5ea)]
    fn rust_7d4552d7871ae5ea(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d4552d7871ae5ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d4552d7871ae5ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D4552D7871AE5EA,
        GROUP_NAME,
        "count_rust_release_d_7d4552d7871ae5ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d4552d7871ae5ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d4552d7871ae5ea)]
    fn reference_7d4552d7871ae5ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d4552d7871ae5ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29a9bba00aefaf83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29A9BBA00AEFAF83,
        GROUP_NAME,
        "count_python_d_d_d_29a9bba00aefaf83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::space_run(args = (8usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::alternating(args = (10usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29a9bba00aefaf83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29a9bba00aefaf83)]
    fn native_29a9bba00aefaf83(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29a9bba00aefaf83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29a9bba00aefaf83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29A9BBA00AEFAF83, GROUP_NAME, "count_rust_d_d_d_29a9bba00aefaf83")]
    #[bench::empty(args = (0usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29a9bba00aefaf83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29a9bba00aefaf83)]
    fn rust_29a9bba00aefaf83(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29a9bba00aefaf83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29a9bba00aefaf83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29A9BBA00AEFAF83,
        GROUP_NAME,
        "count_rust_d_d_d_29a9bba00aefaf83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29a9bba00aefaf83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29a9bba00aefaf83)]
    fn reference_29a9bba00aefaf83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29a9bba00aefaf83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57191e40f9af491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57191E40F9AF491E,
        GROUP_NAME,
        "count_python_d_d_d_57191e40f9af491e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57191e40f9af491e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57191e40f9af491e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57191e40f9af491e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57191e40f9af491e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57191e40f9af491e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57191e40f9af491e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57191e40f9af491e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57191e40f9af491e)]
    #[bench::space_run(args = (8usize), setup = setup_native_57191e40f9af491e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57191e40f9af491e)]
    #[bench::alternating(args = (10usize), setup = setup_native_57191e40f9af491e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57191e40f9af491e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57191e40f9af491e)]
    fn native_57191e40f9af491e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57191e40f9af491e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57191e40f9af491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_57191E40F9AF491E, GROUP_NAME, "count_rust_d_d_d_57191e40f9af491e")]
    #[bench::empty(args = (0usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57191e40f9af491e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57191e40f9af491e)]
    fn rust_57191e40f9af491e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57191e40f9af491e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57191e40f9af491e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57191E40F9AF491E,
        GROUP_NAME,
        "count_rust_d_d_d_57191e40f9af491e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57191e40f9af491e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57191e40f9af491e)]
    fn reference_57191e40f9af491e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57191e40f9af491e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc6b71a50d31d8b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC6B71A50D31D8B5,
        GROUP_NAME,
        "count_python_d_d_d_d_dc6b71a50d31d8b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc6b71a50d31d8b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc6b71a50d31d8b5)]
    fn native_dc6b71a50d31d8b5(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc6b71a50d31d8b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc6b71a50d31d8b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC6B71A50D31D8B5,
        GROUP_NAME,
        "count_rust_d_d_d_d_dc6b71a50d31d8b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc6b71a50d31d8b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc6b71a50d31d8b5)]
    fn rust_dc6b71a50d31d8b5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc6b71a50d31d8b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc6b71a50d31d8b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC6B71A50D31D8B5,
        GROUP_NAME,
        "count_rust_d_d_d_d_dc6b71a50d31d8b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc6b71a50d31d8b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc6b71a50d31d8b5)]
    fn reference_dc6b71a50d31d8b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc6b71a50d31d8b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_267d2d4e76dd9ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_267D2D4E76DD9CE6,
        GROUP_NAME,
        "count_python_s_n_free_distribution_267d2d4e76dd9ce6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::space_run(args = (8usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::alternating(args = (10usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_267d2d4e76dd9ce6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_267d2d4e76dd9ce6)]
    fn native_267d2d4e76dd9ce6(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_267d2d4e76dd9ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_267d2d4e76dd9ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_267D2D4E76DD9CE6,
        GROUP_NAME,
        "count_rust_s_n_free_distribution_267d2d4e76dd9ce6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_267d2d4e76dd9ce6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_267d2d4e76dd9ce6)]
    fn rust_267d2d4e76dd9ce6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_267d2d4e76dd9ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_267d2d4e76dd9ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_267D2D4E76DD9CE6,
        GROUP_NAME,
        "count_rust_s_n_free_distribution_267d2d4e76dd9ce6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_267d2d4e76dd9ce6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_267d2d4e76dd9ce6)]
    fn reference_267d2d4e76dd9ce6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_267d2d4e76dd9ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba80f452864c5f82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA80F452864C5F82,
        GROUP_NAME,
        "count_rust_p_year_0_9_ba80f452864c5f82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba80f452864c5f82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba80f452864c5f82)]
    fn rust_ba80f452864c5f82(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba80f452864c5f82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba80f452864c5f82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA80F452864C5F82,
        GROUP_NAME,
        "count_rust_p_year_0_9_ba80f452864c5f82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba80f452864c5f82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba80f452864c5f82)]
    fn reference_ba80f452864c5f82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba80f452864c5f82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b6c2916f1772b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B6C2916F1772B53,
        GROUP_NAME,
        "count_python_0_1_9_d_8b6c2916f1772b53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b6c2916f1772b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b6c2916f1772b53)]
    fn native_8b6c2916f1772b53(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b6c2916f1772b53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b6c2916f1772b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B6C2916F1772B53,
        GROUP_NAME,
        "count_rust_0_1_9_d_8b6c2916f1772b53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b6c2916f1772b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b6c2916f1772b53)]
    fn rust_8b6c2916f1772b53(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b6c2916f1772b53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b6c2916f1772b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B6C2916F1772B53,
        GROUP_NAME,
        "count_rust_0_1_9_d_8b6c2916f1772b53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b6c2916f1772b53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b6c2916f1772b53)]
    fn reference_8b6c2916f1772b53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b6c2916f1772b53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb712b04183e40a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB712B04183E40A9,
        GROUP_NAME,
        "count_python_backbone_pretrained_blocks_d_fb712b04183e40a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb712b04183e40a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb712b04183e40a9)]
    fn native_fb712b04183e40a9(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb712b04183e40a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb712b04183e40a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB712B04183E40A9,
        GROUP_NAME,
        "count_rust_backbone_pretrained_blocks_d_fb712b04183e40a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb712b04183e40a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb712b04183e40a9)]
    fn rust_fb712b04183e40a9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb712b04183e40a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb712b04183e40a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB712B04183E40A9,
        GROUP_NAME,
        "count_rust_backbone_pretrained_blocks_d_fb712b04183e40a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb712b04183e40a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb712b04183e40a9)]
    fn reference_fb712b04183e40a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb712b04183e40a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8781267892efedc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8781267892EFEDC3,
        GROUP_NAME,
        "count_python_transfer_move_send_s_8781267892efedc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8781267892efedc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8781267892efedc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8781267892efedc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8781267892efedc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8781267892efedc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8781267892efedc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8781267892efedc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8781267892efedc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_8781267892efedc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8781267892efedc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_8781267892efedc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8781267892efedc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8781267892efedc3)]
    fn native_8781267892efedc3(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8781267892efedc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8781267892efedc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8781267892EFEDC3,
        GROUP_NAME,
        "count_rust_transfer_move_send_s_8781267892efedc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8781267892efedc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8781267892efedc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8781267892efedc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8781267892efedc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8781267892efedc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8781267892efedc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8781267892efedc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8781267892efedc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8781267892efedc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8781267892efedc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8781267892efedc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8781267892efedc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8781267892efedc3)]
    fn rust_8781267892efedc3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8781267892efedc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8781267892efedc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8781267892EFEDC3,
        GROUP_NAME,
        "count_rust_transfer_move_send_s_8781267892efedc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8781267892efedc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8781267892efedc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8781267892efedc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8781267892efedc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8781267892efedc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8781267892efedc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8781267892efedc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8781267892efedc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8781267892efedc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8781267892efedc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8781267892efedc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8781267892efedc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8781267892efedc3)]
    fn reference_8781267892efedc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8781267892efedc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1966821c67c22c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1966821C67C22C43,
        GROUP_NAME,
        "count_python_reveal_print_show_repeat_1966821c67c22c43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1966821c67c22c43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1966821c67c22c43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1966821c67c22c43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1966821c67c22c43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1966821c67c22c43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1966821c67c22c43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1966821c67c22c43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1966821c67c22c43)]
    #[bench::space_run(args = (8usize), setup = setup_native_1966821c67c22c43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1966821c67c22c43)]
    #[bench::alternating(args = (10usize), setup = setup_native_1966821c67c22c43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1966821c67c22c43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1966821c67c22c43)]
    fn native_1966821c67c22c43(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1966821c67c22c43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1966821c67c22c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1966821C67C22C43,
        GROUP_NAME,
        "count_rust_reveal_print_show_repeat_1966821c67c22c43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1966821c67c22c43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1966821c67c22c43)]
    fn rust_1966821c67c22c43(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1966821c67c22c43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1966821c67c22c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1966821C67C22C43,
        GROUP_NAME,
        "count_rust_reveal_print_show_repeat_1966821c67c22c43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1966821c67c22c43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1966821c67c22c43)]
    fn reference_1966821c67c22c43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1966821c67c22c43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b6975bb4fa54d1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B6975BB4FA54D1A,
        GROUP_NAME,
        "count_python_s_final_s_response_7b6975bb4fa54d1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b6975bb4fa54d1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b6975bb4fa54d1a)]
    fn native_7b6975bb4fa54d1a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b6975bb4fa54d1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b6975bb4fa54d1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B6975BB4FA54D1A,
        GROUP_NAME,
        "count_rust_s_final_s_response_7b6975bb4fa54d1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b6975bb4fa54d1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b6975bb4fa54d1a)]
    fn rust_7b6975bb4fa54d1a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b6975bb4fa54d1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b6975bb4fa54d1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B6975BB4FA54D1A,
        GROUP_NAME,
        "count_rust_s_final_s_response_7b6975bb4fa54d1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b6975bb4fa54d1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b6975bb4fa54d1a)]
    fn reference_7b6975bb4fa54d1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b6975bb4fa54d1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94c33a5bab3e904e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94C33A5BAB3E904E,
        GROUP_NAME,
        "count_python_a_za_z_w_94c33a5bab3e904e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::space_run(args = (8usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::alternating(args = (10usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94c33a5bab3e904e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94c33a5bab3e904e)]
    fn native_94c33a5bab3e904e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94c33a5bab3e904e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94c33a5bab3e904e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94C33A5BAB3E904E,
        GROUP_NAME,
        "count_rust_a_za_z_w_94c33a5bab3e904e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94c33a5bab3e904e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94c33a5bab3e904e)]
    fn rust_94c33a5bab3e904e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94c33a5bab3e904e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94c33a5bab3e904e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94C33A5BAB3E904E,
        GROUP_NAME,
        "count_rust_a_za_z_w_94c33a5bab3e904e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94c33a5bab3e904e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94c33a5bab3e904e)]
    fn reference_94c33a5bab3e904e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94c33a5bab3e904e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4df10810ca2ba00a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DF10810CA2BA00A,
        GROUP_NAME,
        "count_python_d_d_a_b_4df10810ca2ba00a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4df10810ca2ba00a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4df10810ca2ba00a)]
    fn native_4df10810ca2ba00a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4df10810ca2ba00a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4df10810ca2ba00a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DF10810CA2BA00A,
        GROUP_NAME,
        "count_rust_d_d_a_b_4df10810ca2ba00a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4df10810ca2ba00a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4df10810ca2ba00a)]
    fn rust_4df10810ca2ba00a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4df10810ca2ba00a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4df10810ca2ba00a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DF10810CA2BA00A,
        GROUP_NAME,
        "count_rust_d_d_a_b_4df10810ca2ba00a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4df10810ca2ba00a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4df10810ca2ba00a)]
    fn reference_4df10810ca2ba00a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4df10810ca2ba00a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca020130da41ca40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA020130DA41CA40,
        GROUP_NAME,
        "count_python_column_d_n_ca020130da41ca40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca020130da41ca40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca020130da41ca40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca020130da41ca40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca020130da41ca40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca020130da41ca40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca020130da41ca40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca020130da41ca40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca020130da41ca40)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca020130da41ca40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca020130da41ca40)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca020130da41ca40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca020130da41ca40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca020130da41ca40)]
    fn native_ca020130da41ca40(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca020130da41ca40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca020130da41ca40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA020130DA41CA40,
        GROUP_NAME,
        "count_rust_column_d_n_ca020130da41ca40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca020130da41ca40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca020130da41ca40)]
    fn rust_ca020130da41ca40(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca020130da41ca40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca020130da41ca40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA020130DA41CA40,
        GROUP_NAME,
        "count_rust_column_d_n_ca020130da41ca40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca020130da41ca40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca020130da41ca40)]
    fn reference_ca020130da41ca40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca020130da41ca40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40d700bb594abbde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40D700BB594ABBDE,
        GROUP_NAME,
        "count_python_s_0x_0_9a_40d700bb594abbde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40d700bb594abbde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40d700bb594abbde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40d700bb594abbde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40d700bb594abbde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40d700bb594abbde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40d700bb594abbde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40d700bb594abbde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40d700bb594abbde)]
    #[bench::space_run(args = (8usize), setup = setup_native_40d700bb594abbde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40d700bb594abbde)]
    #[bench::alternating(args = (10usize), setup = setup_native_40d700bb594abbde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40d700bb594abbde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40d700bb594abbde)]
    fn native_40d700bb594abbde(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40d700bb594abbde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40d700bb594abbde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40D700BB594ABBDE,
        GROUP_NAME,
        "count_rust_s_0x_0_9a_40d700bb594abbde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40d700bb594abbde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40d700bb594abbde)]
    fn rust_40d700bb594abbde(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40d700bb594abbde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40d700bb594abbde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40D700BB594ABBDE,
        GROUP_NAME,
        "count_rust_s_0x_0_9a_40d700bb594abbde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40d700bb594abbde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40d700bb594abbde)]
    fn reference_40d700bb594abbde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40d700bb594abbde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc0d49d6af43a0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC0D49D6AF43A0D3,
        GROUP_NAME,
        "count_python_s_set_s_global_bc0d49d6af43a0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc0d49d6af43a0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc0d49d6af43a0d3)]
    fn native_bc0d49d6af43a0d3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc0d49d6af43a0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc0d49d6af43a0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC0D49D6AF43A0D3,
        GROUP_NAME,
        "count_rust_s_set_s_global_bc0d49d6af43a0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc0d49d6af43a0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc0d49d6af43a0d3)]
    fn rust_bc0d49d6af43a0d3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc0d49d6af43a0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc0d49d6af43a0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC0D49D6AF43A0D3,
        GROUP_NAME,
        "count_rust_s_set_s_global_bc0d49d6af43a0d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc0d49d6af43a0d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc0d49d6af43a0d3)]
    fn reference_bc0d49d6af43a0d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc0d49d6af43a0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec232c5ed182b684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC232C5ED182B684,
        GROUP_NAME,
        "count_python_postgresql_enterprisedb_d_d_ec232c5ed182b684"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec232c5ed182b684)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec232c5ed182b684)]
    fn native_ec232c5ed182b684(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec232c5ed182b684"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec232c5ed182b684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC232C5ED182B684,
        GROUP_NAME,
        "count_rust_postgresql_enterprisedb_d_d_ec232c5ed182b684"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec232c5ed182b684)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec232c5ed182b684)]
    fn rust_ec232c5ed182b684(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec232c5ed182b684"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec232c5ed182b684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC232C5ED182B684,
        GROUP_NAME,
        "count_rust_postgresql_enterprisedb_d_d_ec232c5ed182b684"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec232c5ed182b684)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec232c5ed182b684)]
    fn reference_ec232c5ed182b684(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec232c5ed182b684"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2780d33eebd5418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2780D33EEBD5418,
        GROUP_NAME,
        "count_python_p_hours_d_h_a2780d33eebd5418"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2780d33eebd5418)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2780d33eebd5418)]
    fn native_a2780d33eebd5418(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2780d33eebd5418"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2780d33eebd5418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2780D33EEBD5418,
        GROUP_NAME,
        "count_rust_p_hours_d_h_a2780d33eebd5418"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2780d33eebd5418)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2780d33eebd5418)]
    fn rust_a2780d33eebd5418(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2780d33eebd5418"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2780d33eebd5418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2780D33EEBD5418,
        GROUP_NAME,
        "count_rust_p_hours_d_h_a2780d33eebd5418"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2780d33eebd5418)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2780d33eebd5418)]
    fn reference_a2780d33eebd5418(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2780d33eebd5418"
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
                criterion::BenchmarkId::new(NATIVE_CB2A4B7DB981660B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb2a4b7db981660b(regime);
                    bencher.iter(|| native_cb2a4b7db981660b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB2A4B7DB981660B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb2a4b7db981660b(regime);
                    bencher.iter(|| rust_cb2a4b7db981660b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB2A4B7DB981660B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb2a4b7db981660b(regime);
                    bencher.iter(|| reference_cb2a4b7db981660b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90E06039E5A70B52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90e06039e5a70b52(regime);
                    bencher.iter(|| native_90e06039e5a70b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90E06039E5A70B52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90e06039e5a70b52(regime);
                    bencher.iter(|| rust_90e06039e5a70b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90E06039E5A70B52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90e06039e5a70b52(regime);
                    bencher.iter(|| reference_90e06039e5a70b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98EE0C234742D9B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98ee0c234742d9b1(regime);
                    bencher.iter(|| native_98ee0c234742d9b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98EE0C234742D9B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98ee0c234742d9b1(regime);
                    bencher.iter(|| rust_98ee0c234742d9b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98EE0C234742D9B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98ee0c234742d9b1(regime);
                    bencher.iter(|| reference_98ee0c234742d9b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_803D1B8B0E38ECED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_803d1b8b0e38eced(regime);
                    bencher.iter(|| native_803d1b8b0e38eced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_803D1B8B0E38ECED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_803d1b8b0e38eced(regime);
                    bencher.iter(|| rust_803d1b8b0e38eced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_803D1B8B0E38ECED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_803d1b8b0e38eced(regime);
                    bencher.iter(|| reference_803d1b8b0e38eced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA0A017631CB3AA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da0a017631cb3aa0(regime);
                    bencher.iter(|| native_da0a017631cb3aa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA0A017631CB3AA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da0a017631cb3aa0(regime);
                    bencher.iter(|| rust_da0a017631cb3aa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA0A017631CB3AA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da0a017631cb3aa0(regime);
                    bencher.iter(|| reference_da0a017631cb3aa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80787B81B17B0B32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80787b81b17b0b32(regime);
                    bencher.iter(|| native_80787b81b17b0b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80787B81B17B0B32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80787b81b17b0b32(regime);
                    bencher.iter(|| rust_80787b81b17b0b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80787B81B17B0B32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80787b81b17b0b32(regime);
                    bencher.iter(|| reference_80787b81b17b0b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_140FC9BAE9B58641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_140fc9bae9b58641(regime);
                    bencher.iter(|| native_140fc9bae9b58641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_140FC9BAE9B58641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_140fc9bae9b58641(regime);
                    bencher.iter(|| rust_140fc9bae9b58641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_140FC9BAE9B58641.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_140fc9bae9b58641(regime);
                    bencher.iter(|| reference_140fc9bae9b58641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAC9B305C7ADEAD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dac9b305c7adead4(regime);
                    bencher.iter(|| native_dac9b305c7adead4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAC9B305C7ADEAD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dac9b305c7adead4(regime);
                    bencher.iter(|| rust_dac9b305c7adead4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAC9B305C7ADEAD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dac9b305c7adead4(regime);
                    bencher.iter(|| reference_dac9b305c7adead4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E9170D3B260F992.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e9170d3b260f992(regime);
                    bencher.iter(|| rust_4e9170d3b260f992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E9170D3B260F992.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e9170d3b260f992(regime);
                    bencher.iter(|| reference_4e9170d3b260f992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E30C68D179E821D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e30c68d179e821d2(regime);
                    bencher.iter(|| rust_e30c68d179e821d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E30C68D179E821D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e30c68d179e821d2(regime);
                    bencher.iter(|| reference_e30c68d179e821d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44466F41782A3634.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44466f41782a3634(regime);
                    bencher.iter(|| native_44466f41782a3634(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44466F41782A3634.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44466f41782a3634(regime);
                    bencher.iter(|| rust_44466f41782a3634(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44466F41782A3634.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44466f41782a3634(regime);
                    bencher.iter(|| reference_44466f41782a3634(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4841AE4DD6E32EBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4841ae4dd6e32ebf(regime);
                    bencher.iter(|| native_4841ae4dd6e32ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4841AE4DD6E32EBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4841ae4dd6e32ebf(regime);
                    bencher.iter(|| rust_4841ae4dd6e32ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4841AE4DD6E32EBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4841ae4dd6e32ebf(regime);
                    bencher.iter(|| reference_4841ae4dd6e32ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23EFCBC8E06B1A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23efcbc8e06b1a1b(regime);
                    bencher.iter(|| native_23efcbc8e06b1a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23EFCBC8E06B1A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23efcbc8e06b1a1b(regime);
                    bencher.iter(|| rust_23efcbc8e06b1a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23EFCBC8E06B1A1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23efcbc8e06b1a1b(regime);
                    bencher.iter(|| reference_23efcbc8e06b1a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBFB0E6B661E945F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbfb0e6b661e945f(regime);
                    bencher.iter(|| native_fbfb0e6b661e945f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBFB0E6B661E945F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbfb0e6b661e945f(regime);
                    bencher.iter(|| rust_fbfb0e6b661e945f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBFB0E6B661E945F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbfb0e6b661e945f(regime);
                    bencher.iter(|| reference_fbfb0e6b661e945f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D4552D7871AE5EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d4552d7871ae5ea(regime);
                    bencher.iter(|| native_7d4552d7871ae5ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D4552D7871AE5EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d4552d7871ae5ea(regime);
                    bencher.iter(|| rust_7d4552d7871ae5ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D4552D7871AE5EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d4552d7871ae5ea(regime);
                    bencher.iter(|| reference_7d4552d7871ae5ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29A9BBA00AEFAF83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29a9bba00aefaf83(regime);
                    bencher.iter(|| native_29a9bba00aefaf83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29A9BBA00AEFAF83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29a9bba00aefaf83(regime);
                    bencher.iter(|| rust_29a9bba00aefaf83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29A9BBA00AEFAF83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29a9bba00aefaf83(regime);
                    bencher.iter(|| reference_29a9bba00aefaf83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57191E40F9AF491E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57191e40f9af491e(regime);
                    bencher.iter(|| native_57191e40f9af491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57191E40F9AF491E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57191e40f9af491e(regime);
                    bencher.iter(|| rust_57191e40f9af491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57191E40F9AF491E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57191e40f9af491e(regime);
                    bencher.iter(|| reference_57191e40f9af491e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC6B71A50D31D8B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc6b71a50d31d8b5(regime);
                    bencher.iter(|| native_dc6b71a50d31d8b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC6B71A50D31D8B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc6b71a50d31d8b5(regime);
                    bencher.iter(|| rust_dc6b71a50d31d8b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC6B71A50D31D8B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc6b71a50d31d8b5(regime);
                    bencher.iter(|| reference_dc6b71a50d31d8b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_267D2D4E76DD9CE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_267d2d4e76dd9ce6(regime);
                    bencher.iter(|| native_267d2d4e76dd9ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_267D2D4E76DD9CE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_267d2d4e76dd9ce6(regime);
                    bencher.iter(|| rust_267d2d4e76dd9ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_267D2D4E76DD9CE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_267d2d4e76dd9ce6(regime);
                    bencher.iter(|| reference_267d2d4e76dd9ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA80F452864C5F82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba80f452864c5f82(regime);
                    bencher.iter(|| rust_ba80f452864c5f82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA80F452864C5F82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba80f452864c5f82(regime);
                    bencher.iter(|| reference_ba80f452864c5f82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B6C2916F1772B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b6c2916f1772b53(regime);
                    bencher.iter(|| native_8b6c2916f1772b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B6C2916F1772B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b6c2916f1772b53(regime);
                    bencher.iter(|| rust_8b6c2916f1772b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B6C2916F1772B53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b6c2916f1772b53(regime);
                    bencher.iter(|| reference_8b6c2916f1772b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB712B04183E40A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb712b04183e40a9(regime);
                    bencher.iter(|| native_fb712b04183e40a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB712B04183E40A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb712b04183e40a9(regime);
                    bencher.iter(|| rust_fb712b04183e40a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB712B04183E40A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb712b04183e40a9(regime);
                    bencher.iter(|| reference_fb712b04183e40a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8781267892EFEDC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8781267892efedc3(regime);
                    bencher.iter(|| native_8781267892efedc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8781267892EFEDC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8781267892efedc3(regime);
                    bencher.iter(|| rust_8781267892efedc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8781267892EFEDC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8781267892efedc3(regime);
                    bencher.iter(|| reference_8781267892efedc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1966821C67C22C43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1966821c67c22c43(regime);
                    bencher.iter(|| native_1966821c67c22c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1966821C67C22C43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1966821c67c22c43(regime);
                    bencher.iter(|| rust_1966821c67c22c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1966821C67C22C43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1966821c67c22c43(regime);
                    bencher.iter(|| reference_1966821c67c22c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B6975BB4FA54D1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b6975bb4fa54d1a(regime);
                    bencher.iter(|| native_7b6975bb4fa54d1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B6975BB4FA54D1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b6975bb4fa54d1a(regime);
                    bencher.iter(|| rust_7b6975bb4fa54d1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B6975BB4FA54D1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b6975bb4fa54d1a(regime);
                    bencher.iter(|| reference_7b6975bb4fa54d1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94C33A5BAB3E904E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94c33a5bab3e904e(regime);
                    bencher.iter(|| native_94c33a5bab3e904e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94C33A5BAB3E904E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94c33a5bab3e904e(regime);
                    bencher.iter(|| rust_94c33a5bab3e904e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94C33A5BAB3E904E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94c33a5bab3e904e(regime);
                    bencher.iter(|| reference_94c33a5bab3e904e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DF10810CA2BA00A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4df10810ca2ba00a(regime);
                    bencher.iter(|| native_4df10810ca2ba00a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DF10810CA2BA00A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4df10810ca2ba00a(regime);
                    bencher.iter(|| rust_4df10810ca2ba00a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DF10810CA2BA00A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4df10810ca2ba00a(regime);
                    bencher.iter(|| reference_4df10810ca2ba00a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA020130DA41CA40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca020130da41ca40(regime);
                    bencher.iter(|| native_ca020130da41ca40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA020130DA41CA40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca020130da41ca40(regime);
                    bencher.iter(|| rust_ca020130da41ca40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA020130DA41CA40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca020130da41ca40(regime);
                    bencher.iter(|| reference_ca020130da41ca40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40D700BB594ABBDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40d700bb594abbde(regime);
                    bencher.iter(|| native_40d700bb594abbde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40D700BB594ABBDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40d700bb594abbde(regime);
                    bencher.iter(|| rust_40d700bb594abbde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40D700BB594ABBDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40d700bb594abbde(regime);
                    bencher.iter(|| reference_40d700bb594abbde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC0D49D6AF43A0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc0d49d6af43a0d3(regime);
                    bencher.iter(|| native_bc0d49d6af43a0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC0D49D6AF43A0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc0d49d6af43a0d3(regime);
                    bencher.iter(|| rust_bc0d49d6af43a0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC0D49D6AF43A0D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc0d49d6af43a0d3(regime);
                    bencher.iter(|| reference_bc0d49d6af43a0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC232C5ED182B684.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec232c5ed182b684(regime);
                    bencher.iter(|| native_ec232c5ed182b684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC232C5ED182B684.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec232c5ed182b684(regime);
                    bencher.iter(|| rust_ec232c5ed182b684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC232C5ED182B684.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec232c5ed182b684(regime);
                    bencher.iter(|| reference_ec232c5ed182b684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2780D33EEBD5418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2780d33eebd5418(regime);
                    bencher.iter(|| native_a2780d33eebd5418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2780D33EEBD5418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2780d33eebd5418(regime);
                    bencher.iter(|| rust_a2780d33eebd5418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2780D33EEBD5418.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2780d33eebd5418(regime);
                    bencher.iter(|| reference_a2780d33eebd5418(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CB2A4B7DB981660B , RUST_CB2A4B7DB981660B , REFERENCE_CB2A4B7DB981660B , NATIVE_90E06039E5A70B52 , RUST_90E06039E5A70B52 , REFERENCE_90E06039E5A70B52 , NATIVE_98EE0C234742D9B1 , RUST_98EE0C234742D9B1 , REFERENCE_98EE0C234742D9B1 , NATIVE_803D1B8B0E38ECED , RUST_803D1B8B0E38ECED , REFERENCE_803D1B8B0E38ECED , NATIVE_DA0A017631CB3AA0 , RUST_DA0A017631CB3AA0 , REFERENCE_DA0A017631CB3AA0 , NATIVE_80787B81B17B0B32 , RUST_80787B81B17B0B32 , REFERENCE_80787B81B17B0B32 , NATIVE_140FC9BAE9B58641 , RUST_140FC9BAE9B58641 , REFERENCE_140FC9BAE9B58641 , NATIVE_DAC9B305C7ADEAD4 , RUST_DAC9B305C7ADEAD4 , REFERENCE_DAC9B305C7ADEAD4 , RUST_4E9170D3B260F992 , REFERENCE_4E9170D3B260F992 , RUST_E30C68D179E821D2 , REFERENCE_E30C68D179E821D2 , NATIVE_44466F41782A3634 , RUST_44466F41782A3634 , REFERENCE_44466F41782A3634 , NATIVE_4841AE4DD6E32EBF , RUST_4841AE4DD6E32EBF , REFERENCE_4841AE4DD6E32EBF , NATIVE_23EFCBC8E06B1A1B , RUST_23EFCBC8E06B1A1B , REFERENCE_23EFCBC8E06B1A1B , NATIVE_FBFB0E6B661E945F , RUST_FBFB0E6B661E945F , REFERENCE_FBFB0E6B661E945F , NATIVE_7D4552D7871AE5EA , RUST_7D4552D7871AE5EA , REFERENCE_7D4552D7871AE5EA , NATIVE_29A9BBA00AEFAF83 , RUST_29A9BBA00AEFAF83 , REFERENCE_29A9BBA00AEFAF83 , NATIVE_57191E40F9AF491E , RUST_57191E40F9AF491E , REFERENCE_57191E40F9AF491E , NATIVE_DC6B71A50D31D8B5 , RUST_DC6B71A50D31D8B5 , REFERENCE_DC6B71A50D31D8B5 , NATIVE_267D2D4E76DD9CE6 , RUST_267D2D4E76DD9CE6 , REFERENCE_267D2D4E76DD9CE6 , RUST_BA80F452864C5F82 , REFERENCE_BA80F452864C5F82 , NATIVE_8B6C2916F1772B53 , RUST_8B6C2916F1772B53 , REFERENCE_8B6C2916F1772B53 , NATIVE_FB712B04183E40A9 , RUST_FB712B04183E40A9 , REFERENCE_FB712B04183E40A9 , NATIVE_8781267892EFEDC3 , RUST_8781267892EFEDC3 , REFERENCE_8781267892EFEDC3 , NATIVE_1966821C67C22C43 , RUST_1966821C67C22C43 , REFERENCE_1966821C67C22C43 , NATIVE_7B6975BB4FA54D1A , RUST_7B6975BB4FA54D1A , REFERENCE_7B6975BB4FA54D1A , NATIVE_94C33A5BAB3E904E , RUST_94C33A5BAB3E904E , REFERENCE_94C33A5BAB3E904E , NATIVE_4DF10810CA2BA00A , RUST_4DF10810CA2BA00A , REFERENCE_4DF10810CA2BA00A , NATIVE_CA020130DA41CA40 , RUST_CA020130DA41CA40 , REFERENCE_CA020130DA41CA40 , NATIVE_40D700BB594ABBDE , RUST_40D700BB594ABBDE , REFERENCE_40D700BB594ABBDE , NATIVE_BC0D49D6AF43A0D3 , RUST_BC0D49D6AF43A0D3 , REFERENCE_BC0D49D6AF43A0D3 , NATIVE_EC232C5ED182B684 , RUST_EC232C5ED182B684 , REFERENCE_EC232C5ED182B684 , NATIVE_A2780D33EEBD5418 , RUST_A2780D33EEBD5418 , REFERENCE_A2780D33EEBD5418] , } , } ,);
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
