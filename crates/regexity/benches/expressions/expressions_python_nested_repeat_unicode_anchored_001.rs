//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^(?P<name>\\w+)\\*((?P<num>[0-9]+)\\*?)?$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(?P<name>\\w+)\\*((?P<num>[0-9]+)\\*?)?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?P<first>\\w{4})(..(?P<last>\\w{4}))?\\W+;\\W+(?P<prop>\\w+)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(?P<first>\\w{4})(..(?P<last>\\w{4}))?\\W+;\\W+(?P<prop>\\w+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(#{2,6})\\s+(?:\\d+(?:\\.\\d+)*\\.?\\s+)(.*)$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(#{2,6})\\s+(?:\\d+(?:\\.\\d+)*\\.?\\s+)(.*)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(#{1,6}) (.+?)(\\s*\\{\\s*#.*\\s*\\})?\\s*$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(#{1,6}) (.+?)(\\s*\\{\\s*#.*\\s*\\})?\\s*$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(#{1,6}) (.+?)(?:\\s*\\{\\s*(#.*)\\s*\\})?\\s*$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(#{1,6}) (.+?)(?:\\s*\\{\\s*(#.*)\\s*\\})?\\s*$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(.*?)(:\\d+)?$", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(.*?)(:\\d+)?$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^([\\w.]*?)(\\(.*?\\))?$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^([\\w.]*?)(\\(.*?\\))?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^([a-zA-Z0-9\\-\\.]*)(?:\\:(\\d*))?$",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^([a-zA-Z0-9\\-\\.]*)(?:\\:(\\d*))?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(?P<sign>[-+]?)P(?:(?P<days>\\d+(.\\d+)?)D)?(?:T(?:(?P<hours>\\d+(.\\d+)?)H)?(?:(?P<minutes>\\d+(.\\d+)?)M)?(?:(?P<seconds>\\d+(.\\d+)?)S)?)?$",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(?P<sign>[-+]?)P(?:(?P<days>\\d+(.\\d+)?)D)?(?:T(?:(?P<hours>\\d+(.\\d+)?)H)?(?:(?P<minutes>\\d+(.\\d+)?)M)?(?:(?P<seconds>\\d+(.\\d+)?)S)?)?$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?P<host>[^:]+|\\[.+\\])(?::(?P<port>\\d+))?$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?P<host>[^:]+|\\[.+\\])(?::(?P<port>\\d+))?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(C|CC)(_(\\d+))?$", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(C|CC)(_(\\d+))?$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(R|RR)(_(\\d+))?$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(R|RR)(_(\\d+))?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?P<dir>sunrise|sunset)(?:\\s+[+-]\\s+(?P<hours>\\d+):(?P<minutes>\\d+):(?P<seconds>\\d+)(?:\\.(?P<microseconds>\\d+))?)?",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?P<dir>sunrise|sunset)(?:\\s+[+-]\\s+(?P<hours>\\d+):(?P<minutes>\\d+):(?P<seconds>\\d+)(?:\\.(?P<microseconds>\\d+))?)?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(void|int|long|double|float|boolean|byte|char|short|[A-Z][a-zA-Z0-9_$]*(?:<[^>]+>)?(?:\\[\\])*|[a-z][a-zA-Z0-9_$]*(?:\\[\\])*)$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(void|int|long|double|float|boolean|byte|char|short|[A-Z][a-zA-Z0-9_$]*(?:<[^>]+>)?(?:\\[\\])*|[a-z][a-zA-Z0-9_$]*(?:\\[\\])*)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^\\S+( [0-9A-Fa-f]+)* . _*(?P<symbol>\\w+)",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^\\S+( [0-9A-Fa-f]+)* . _*(?P<symbol>\\w+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\d+(?:,\\d+)*$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\d+(?:,\\d+)*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\d+(\\.\\d+){0,3}$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\d+(\\.\\d+){0,3}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[^/:]+/[^/:]+(?:@[^/:]+)?(?::[^/:]+)?$",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[^/:]+/[^/:]+(?:@[^/:]+)?(?::[^/:]+)?$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^([^-]*-)*[mg](cc|\\+\\+)(-\\d+(\\.\\d+){0,2})?$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^([^-]*-)*[mg](cc|\\+\\+)(-\\d+(\\.\\d+){0,2})?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^([^-]*-)*clang(\\+\\+)?(-\\d+(\\.\\d+){0,2})?$",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^([^-]*-)*clang(\\+\\+)?(-\\d+(\\.\\d+){0,2})?$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:;\\s*(?:(server_no_context_takeover)|(client_no_context_takeover)|(server_max_window_bits(?:=(\\d+))?)|(client_max_window_bits(?:=(\\d+))?)))*$",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?:;\\s*(?:(server_no_context_takeover)|(client_no_context_takeover)|(server_max_window_bits(?:=(\\d+))?)|(client_max_window_bits(?:=(\\d+))?)))*$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^\\s*([A-Za-z_][\\w\\s\\*]*?)\\s+([A-Za-z_]\\w*)\\s*(\\[[^\\]]*\\])?\\s*;",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^\\s*([A-Za-z_][\\w\\s\\*]*?)\\s+([A-Za-z_]\\w*)\\s*(\\[[^\\]]*\\])?\\s*;",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\s*(\\d*\\.?\\d+)\\s*(\\w+)?", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\s*(\\d*\\.?\\d+)\\s*(\\w+)?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*((?::(?P<role>\\S+):)?`(?P<name>~?[a-zA-Z0-9_.-]+)`| (?P<name2>~?[a-zA-Z0-9_.-]+))\\s*",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\s*((?::(?P<role>\\S+):)?`(?P<name>~?[a-zA-Z0-9_.-]+)`| (?P<name2>~?[a-zA-Z0-9_.-]+))\\s*",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s*(:(?P<role>\\w+):`(?P<name>(?:~\\w+\\.)?[a-zA-Z0-9_.-]+)`| (?P<name2>[a-zA-Z0-9_.-]+))\\s*",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\s*(:(?P<role>\\w+):`(?P<name>(?:~\\w+\\.)?[a-zA-Z0-9_.-]+)`| (?P<name2>[a-zA-Z0-9_.-]+))\\s*",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\s*(?:-\\s+)*(?:[\\w\\s]+:\\s+)?(?P<value>[\\\"\\'].*?\\s*)$",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\s*(?:-\\s+)*(?:[\\w\\s]+:\\s+)?(?P<value>[\\\"\\'].*?\\s*)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\s*(?:-\\s+)*(?:[\\w\\s]+:\\s+)?(?P<value>\\{\\{.*}})",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\s*(?:-\\s+)*(?:[\\w\\s]+:\\s+)?(?P<value>\\{\\{.*}})",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\s*(?:-\\s+)*(?:[\\w\\s\\[\\]{}]+:\\s+)?(?P<value>.*)$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\s*(?:-\\s+)*(?:[\\w\\s\\[\\]{}]+:\\s+)?(?P<value>.*)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\s*(#.*)?$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\s*(#.*)?$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^\\s*[\\[【(（]?\\s*(?:(?P<label>[\\w\\u4e00-\\u9fff][\\w\\u4e00-\\u9fff ._-]{0,40}?)\\s+)?(?P<index>\\d{1,3})\\s*/\\s*(?P<total>\\d{1,3})\\s*[\\]】)）]?",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^\\s*[\\[【(（]?\\s*(?:(?P<label>[\\w\\u4e00-\\u9fff][\\w\\u4e00-\\u9fff ._-]{0,40}?)\\s+)?(?P<index>\\d{1,3})\\s*/\\s*(?P<total>\\d{1,3})\\s*[\\]】)）]?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\s*-\\s*(?P<timestamp>[0-9T:-]+Z)\\s+[–-]\\s+(?P<agent>\\S+(?:\\s+\\S+)*?)\\s+[–-]\\s+(?:shell_pid=(?P<shell>\\S*)\\s+[–-]\\s+)?lane=(?P<lane>[a-z_]+)\\s+[–-]\\s+(?P<note>.*)$",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^\\s*-\\s*(?P<timestamp>[0-9T:-]+Z)\\s+[–-]\\s+(?P<agent>\\S+(?:\\s+\\S+)*?)\\s+[–-]\\s+(?:shell_pid=(?P<shell>\\S*)\\s+[–-]\\s+)?lane=(?P<lane>[a-z_]+)\\s+[–-]\\s+(?P<note>.*)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\s*=\\s*\\\"([^\\\"\\\\]*(?:\\\\.[^\\\"\\\\]*)*)\\\"",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\s*=\\s*\\\"([^\\\"\\\\]*(?:\\\\.[^\\\"\\\\]*)*)\\\"",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9491usize,
        id: "8cf29711964773c4",
        pattern: "^(?P<name>\\w+)\\*((?P<num>[0-9]+)\\*?)?$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/utils.py#L402",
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
        index: 15102usize,
        id: "960ded6806765b27",
        pattern: "^(?P<first>\\w{4})(..(?P<last>\\w{4}))?\\W+;\\W+(?P<prop>\\w+)",
        engine: "Python re",
        url: "https://github.com/halogenOS/android_frameworks_base_archived/blob/4efe73916714fde4a9ea12a2af00b15b1dfff7e7/tools/aapt2/tools/extract_unicode_properties.py#L39",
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
        index: 15139usize,
        id: "4c807429757d8533",
        pattern: "^(#{2,6})\\s+(?:\\d+(?:\\.\\d+)*\\.?\\s+)(.*)$",
        engine: "Python re",
        url: "https://github.com/SzeChunYiu/ORION/blob/01a3861b559dcb3e81d1c75a09a1b53959a36ef0/papers/orion-08-typed-state/submission_tmlr/build_tmlr_source.py#L18",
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
        index: 8744usize,
        id: "2b4d7d5bfe254b5a",
        pattern: "^(#{1,6}) (.+?)(\\s*\\{\\s*#.*\\s*\\})?\\s*$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L7",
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
        index: 8743usize,
        id: "5ec612625a88f55c",
        pattern: "^(#{1,6}) (.+?)(?:\\s*\\{\\s*(#.*)\\s*\\})?\\s*$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/doc_parsing_utils.py#L8",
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
        index: 8878usize,
        id: "a7dbb2f63d89b25e",
        pattern: "^(.*?)(:\\d+)?$",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/base/handlers.py#L565",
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
        index: 9746usize,
        id: "0b0c699351dbd8dc",
        pattern: "^([\\w.]*?)(\\(.*?\\))?$",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/markup.py#L17",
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
        index: 9838usize,
        id: "032010dd92323f1d",
        pattern: "^([a-zA-Z0-9\\-\\.]*)(?:\\:(\\d*))?$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L3825",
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
        index: 9503usize,
        id: "94ef97ebc2e6e8c0",
        pattern: "^(?P<sign>[-+]?)P(?:(?P<days>\\d+(.\\d+)?)D)?(?:T(?:(?P<hours>\\d+(.\\d+)?)H)?(?:(?P<minutes>\\d+(.\\d+)?)M)?(?:(?P<seconds>\\d+(.\\d+)?)S)?)?$",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/v1/datetime_parse.py#L45",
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
        index: 9482usize,
        id: "c4f1502098b7c6e4",
        pattern: "^(?P<host>[^:]+|\\[.+\\])(?::(?P<port>\\d+))?$",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/net/http/url.py#L18",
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
        index: 9540usize,
        id: "1aaac66ca691f19c",
        pattern: "^(C|CC)(_(\\d+))?$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyoptions.py#L411",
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
        index: 9593usize,
        id: "c93bd3b6c819b935",
        pattern: "^(R|RR)(_(\\d+))?$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyoptions.py#L410",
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
        index: 14963usize,
        id: "f5278177df9f76d9",
        pattern: "^(?P<dir>sunrise|sunset)(?:\\s+[+-]\\s+(?P<hours>\\d+):(?P<minutes>\\d+):(?P<seconds>\\d+)(?:\\.(?P<microseconds>\\d+))?)?",
        engine: "Python re",
        url: "https://github.com/AppDaemon/appdaemon/blob/b8b06ba7e39b19674c49c2e0d196f10f422a107c/appdaemon/scheduler.py#L36",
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
        index: 15397usize,
        id: "e20457a4fae76c54",
        pattern: "^(void|int|long|double|float|boolean|byte|char|short|[A-Z][a-zA-Z0-9_$]*(?:<[^>]+>)?(?:\\[\\])*|[a-z][a-zA-Z0-9_$]*(?:\\[\\])*)$",
        engine: "Python re",
        url: "https://github.com/ProxyLandLLC/Dreambot-MCP-w-Best-Practices-4.0-API/blob/85b11808fc925f47958a31f503147c591ccb3538/tests/validation/test_java_syntax.py#L85",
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
        index: 15270usize,
        id: "8945222761bcade2",
        pattern: "^\\S+( [0-9A-Fa-f]+)* . _*(?P<symbol>\\w+)",
        engine: "Python re",
        url: "https://github.com/ruuvi/ruuvi.gateway_esp.c/blob/3530e6e650a07c6bec5a7a6a9974fcd279f5cd96/components/mbedtls/mbedtls/tests/scripts/check_names.py#L755",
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
        index: 15093usize,
        id: "0916534859d41b1b",
        pattern: "^\\d+(?:,\\d+)*$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L29",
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
        index: 11966usize,
        id: "b1366c932ccff757",
        pattern: "^\\d+(\\.\\d+){0,3}$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/sessionmanager.py#L63",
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
        index: 11350usize,
        id: "40779e4fe3d00398",
        pattern: "^[^/:]+/[^/:]+(?:@[^/:]+)?(?::[^/:]+)?$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/integrations/hub_kernels.py#L614",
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
        index: 15113usize,
        id: "360cffd4a8deb3b1",
        pattern: "^([^-]*-)*[mg](cc|\\+\\+)(-\\d+(\\.\\d+){0,2})?$",
        engine: "Python re",
        url: "https://github.com/Kaz205/clang-releases/blob/521d7a79531a35ffe01b2118051ad976c7b1e2f5/lib/libscanbuild/compilation.py#L53",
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
        index: 15114usize,
        id: "ad2f82a277f06af7",
        pattern: "^([^-]*-)*clang(\\+\\+)?(-\\d+(\\.\\d+){0,2})?$",
        engine: "Python re",
        url: "https://github.com/Kaz205/clang-releases/blob/521d7a79531a35ffe01b2118051ad976c7b1e2f5/lib/libscanbuild/compilation.py#L54",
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
        index: 9074usize,
        id: "edc0a6664241faf7",
        pattern: "^(?:;\\s*(?:(server_no_context_takeover)|(client_no_context_takeover)|(server_max_window_bits(?:=(\\d+))?)|(client_max_window_bits(?:=(\\d+))?)))*$",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/_websocket/helpers.py#L67",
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
        index: 15015usize,
        id: "afe372b489d1692e",
        pattern: "^\\s*([A-Za-z_][\\w\\s\\*]*?)\\s+([A-Za-z_]\\w*)\\s*(\\[[^\\]]*\\])?\\s*;",
        engine: "Python re",
        url: "https://github.com/sp00nznet/ps3recomp/blob/8a26ba66bae110438b0378b715b43c34bf83a2a8/tools/dwarf_abi.py#L137",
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
        index: 12094usize,
        id: "d3c28f26946874c2",
        pattern: "^\\s*(\\d*\\.?\\d+)\\s*(\\w+)?",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/types.py#L2138",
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
        index: 12039usize,
        id: "acc75d3c4d9f37a7",
        pattern: "^\\s*((?::(?P<role>\\S+):)?`(?P<name>~?[a-zA-Z0-9_.-]+)`| (?P<name2>~?[a-zA-Z0-9_.-]+))\\s*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L322",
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
        index: 15468usize,
        id: "698b06cc651e6485",
        pattern: "^\\s*(:(?P<role>\\w+):`(?P<name>(?:~\\w+\\.)?[a-zA-Z0-9_.-]+)`| (?P<name2>[a-zA-Z0-9_.-]+))\\s*",
        engine: "Python re",
        url: "https://github.com/NL2Code/CodeS/blob/0b624ab4ef22b0d9d223f274a986eb27fe090c88/repos/astroML-main/doc/sphinxext/numpy_ext/docscrape.py#L229",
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
        index: 12055usize,
        id: "81ab18bc0dbed197",
        pattern: "^\\s*(?:-\\s+)*(?:[\\w\\s]+:\\s+)?(?P<value>[\\\"\\'].*?\\s*)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_yaml/_errors.py#L112",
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
        index: 12056usize,
        id: "fb2c25604ca82026",
        pattern: "^\\s*(?:-\\s+)*(?:[\\w\\s]+:\\s+)?(?P<value>\\{\\{.*}})",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_yaml/_errors.py#L73",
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
        index: 12054usize,
        id: "10808869193b723e",
        pattern: "^\\s*(?:-\\s+)*(?:[\\w\\s\\[\\]{}]+:\\s+)?(?P<value>.*)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_yaml/_errors.py#L92",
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
        index: 12033usize,
        id: "0c518fc2cd4ca3c5",
        pattern: "^\\s*(#.*)?$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/pycode/parser.py#L28",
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
        index: 15368usize,
        id: "3d200c1f08f5f5ce",
        pattern: "^\\s*[\\[【(（]?\\s*(?:(?P<label>[\\w\\u4e00-\\u9fff][\\w\\u4e00-\\u9fff ._-]{0,40}?)\\s+)?(?P<index>\\d{1,3})\\s*/\\s*(?P<total>\\d{1,3})\\s*[\\]】)）]?",
        engine: "Python re",
        url: "https://github.com/dannytsao/PersonalKM/blob/71941a55f6dd4254e8f906de8990cc01ea8cec31/src/personalkm/capture/link_processor.py#L20",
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
        index: 15508usize,
        id: "adac98d5914b1cd0",
        pattern: "^\\s*-\\s*(?P<timestamp>[0-9T:-]+Z)\\s+[–-]\\s+(?P<agent>\\S+(?:\\s+\\S+)*?)\\s+[–-]\\s+(?:shell_pid=(?P<shell>\\S*)\\s+[–-]\\s+)?lane=(?P<lane>[a-z_]+)\\s+[–-]\\s+(?P<note>.*)$",
        engine: "Python re",
        url: "https://github.com/kameas-ai/kenaz-ml/blob/ab59bba1abc12e2b5ffc1e7ec699de698212eddf/.kittify/scripts/tasks/task_helpers_shared.py#L514",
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
        index: 12145usize,
        id: "c043ff747204469b",
        pattern: "^\\s*=\\s*\\\"([^\\\"\\\\]*(?:\\\\.[^\\\"\\\\]*)*)\\\"",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L346",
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
    fn setup_native_8cf29711964773c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CF29711964773C4,
        GROUP_NAME,
        "count_python_p_name_w_p_8cf29711964773c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cf29711964773c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cf29711964773c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cf29711964773c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cf29711964773c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cf29711964773c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cf29711964773c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cf29711964773c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cf29711964773c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cf29711964773c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cf29711964773c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cf29711964773c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cf29711964773c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cf29711964773c4)]
    fn native_8cf29711964773c4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cf29711964773c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cf29711964773c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CF29711964773C4,
        GROUP_NAME,
        "count_rust_p_name_w_p_8cf29711964773c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cf29711964773c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cf29711964773c4)]
    fn rust_8cf29711964773c4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cf29711964773c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cf29711964773c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CF29711964773C4,
        GROUP_NAME,
        "count_rust_p_name_w_p_8cf29711964773c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cf29711964773c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cf29711964773c4)]
    fn reference_8cf29711964773c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cf29711964773c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_960ded6806765b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_960DED6806765B27,
        GROUP_NAME,
        "count_python_p_first_w_4_960ded6806765b27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_960ded6806765b27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_960ded6806765b27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_960ded6806765b27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_960ded6806765b27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_960ded6806765b27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_960ded6806765b27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_960ded6806765b27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_960ded6806765b27)]
    #[bench::space_run(args = (8usize), setup = setup_native_960ded6806765b27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_960ded6806765b27)]
    #[bench::alternating(args = (10usize), setup = setup_native_960ded6806765b27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_960ded6806765b27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_960ded6806765b27)]
    fn native_960ded6806765b27(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_960ded6806765b27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_960ded6806765b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_960DED6806765B27,
        GROUP_NAME,
        "count_rust_p_first_w_4_960ded6806765b27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_960ded6806765b27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_960ded6806765b27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_960ded6806765b27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_960ded6806765b27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_960ded6806765b27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_960ded6806765b27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_960ded6806765b27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_960ded6806765b27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_960ded6806765b27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_960ded6806765b27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_960ded6806765b27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_960ded6806765b27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_960ded6806765b27)]
    fn rust_960ded6806765b27(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_960ded6806765b27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_960ded6806765b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_960DED6806765B27,
        GROUP_NAME,
        "count_rust_p_first_w_4_960ded6806765b27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_960ded6806765b27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_960ded6806765b27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_960ded6806765b27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_960ded6806765b27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_960ded6806765b27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_960ded6806765b27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_960ded6806765b27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_960ded6806765b27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_960ded6806765b27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_960ded6806765b27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_960ded6806765b27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_960ded6806765b27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_960ded6806765b27)]
    fn reference_960ded6806765b27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_960ded6806765b27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c807429757d8533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C807429757D8533,
        GROUP_NAME,
        "count_python_2_6_s_d_4c807429757d8533"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c807429757d8533)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c807429757d8533)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c807429757d8533)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c807429757d8533)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c807429757d8533)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c807429757d8533)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c807429757d8533)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c807429757d8533)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c807429757d8533)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c807429757d8533)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c807429757d8533)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c807429757d8533)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c807429757d8533)]
    fn native_4c807429757d8533(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c807429757d8533"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c807429757d8533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C807429757D8533,
        GROUP_NAME,
        "count_rust_2_6_s_d_4c807429757d8533"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c807429757d8533)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c807429757d8533)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c807429757d8533)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c807429757d8533)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c807429757d8533)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c807429757d8533)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c807429757d8533)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c807429757d8533)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c807429757d8533)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c807429757d8533)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c807429757d8533)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c807429757d8533)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c807429757d8533)]
    fn rust_4c807429757d8533(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c807429757d8533"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c807429757d8533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C807429757D8533,
        GROUP_NAME,
        "count_rust_2_6_s_d_4c807429757d8533"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c807429757d8533)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c807429757d8533)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c807429757d8533)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c807429757d8533)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c807429757d8533)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c807429757d8533)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c807429757d8533)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c807429757d8533)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c807429757d8533)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c807429757d8533)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c807429757d8533)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c807429757d8533)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c807429757d8533)]
    fn reference_4c807429757d8533(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c807429757d8533"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b4d7d5bfe254b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B4D7D5BFE254B5A,
        GROUP_NAME,
        "count_python_1_6_s_s_2b4d7d5bfe254b5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b4d7d5bfe254b5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b4d7d5bfe254b5a)]
    fn native_2b4d7d5bfe254b5a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b4d7d5bfe254b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b4d7d5bfe254b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B4D7D5BFE254B5A,
        GROUP_NAME,
        "count_rust_1_6_s_s_2b4d7d5bfe254b5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b4d7d5bfe254b5a)]
    fn rust_2b4d7d5bfe254b5a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b4d7d5bfe254b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b4d7d5bfe254b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B4D7D5BFE254B5A,
        GROUP_NAME,
        "count_rust_1_6_s_s_2b4d7d5bfe254b5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b4d7d5bfe254b5a)]
    fn reference_2b4d7d5bfe254b5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b4d7d5bfe254b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ec612625a88f55c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EC612625A88F55C,
        GROUP_NAME,
        "count_python_1_6_s_s_5ec612625a88f55c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ec612625a88f55c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ec612625a88f55c)]
    fn native_5ec612625a88f55c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ec612625a88f55c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ec612625a88f55c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EC612625A88F55C,
        GROUP_NAME,
        "count_rust_1_6_s_s_5ec612625a88f55c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ec612625a88f55c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ec612625a88f55c)]
    fn rust_5ec612625a88f55c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ec612625a88f55c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ec612625a88f55c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EC612625A88F55C,
        GROUP_NAME,
        "count_rust_1_6_s_s_5ec612625a88f55c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ec612625a88f55c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ec612625a88f55c)]
    fn reference_5ec612625a88f55c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ec612625a88f55c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7dbb2f63d89b25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A7DBB2F63D89B25E, GROUP_NAME, "count_python_d_a7dbb2f63d89b25e")]
    #[bench::empty(args = (0usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7dbb2f63d89b25e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7dbb2f63d89b25e)]
    fn native_a7dbb2f63d89b25e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7dbb2f63d89b25e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7dbb2f63d89b25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A7DBB2F63D89B25E, GROUP_NAME, "count_rust_d_a7dbb2f63d89b25e")]
    #[bench::empty(args = (0usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7dbb2f63d89b25e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7dbb2f63d89b25e)]
    fn rust_a7dbb2f63d89b25e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7dbb2f63d89b25e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7dbb2f63d89b25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7DBB2F63D89B25E,
        GROUP_NAME,
        "count_rust_d_a7dbb2f63d89b25e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7dbb2f63d89b25e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7dbb2f63d89b25e)]
    fn reference_a7dbb2f63d89b25e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7dbb2f63d89b25e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b0c699351dbd8dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0B0C699351DBD8DC, GROUP_NAME, "count_python_w_0b0c699351dbd8dc")]
    #[bench::empty(args = (0usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b0c699351dbd8dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b0c699351dbd8dc)]
    fn native_0b0c699351dbd8dc(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b0c699351dbd8dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b0c699351dbd8dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0B0C699351DBD8DC, GROUP_NAME, "count_rust_w_0b0c699351dbd8dc")]
    #[bench::empty(args = (0usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b0c699351dbd8dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b0c699351dbd8dc)]
    fn rust_0b0c699351dbd8dc(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b0c699351dbd8dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b0c699351dbd8dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B0C699351DBD8DC,
        GROUP_NAME,
        "count_rust_w_0b0c699351dbd8dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b0c699351dbd8dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b0c699351dbd8dc)]
    fn reference_0b0c699351dbd8dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b0c699351dbd8dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_032010dd92323f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_032010DD92323F1D,
        GROUP_NAME,
        "count_python_a_za_z0_9_032010dd92323f1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_032010dd92323f1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_032010dd92323f1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_032010dd92323f1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_032010dd92323f1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_032010dd92323f1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_032010dd92323f1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_032010dd92323f1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_032010dd92323f1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_032010dd92323f1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_032010dd92323f1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_032010dd92323f1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_032010dd92323f1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_032010dd92323f1d)]
    fn native_032010dd92323f1d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_032010dd92323f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_032010dd92323f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_032010DD92323F1D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_032010dd92323f1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_032010dd92323f1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_032010dd92323f1d)]
    fn rust_032010dd92323f1d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_032010dd92323f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_032010dd92323f1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_032010DD92323F1D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_032010dd92323f1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_032010dd92323f1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_032010dd92323f1d)]
    fn reference_032010dd92323f1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_032010dd92323f1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94ef97ebc2e6e8c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94EF97EBC2E6E8C0,
        GROUP_NAME,
        "count_python_p_sign_p_p_94ef97ebc2e6e8c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94ef97ebc2e6e8c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94ef97ebc2e6e8c0)]
    fn native_94ef97ebc2e6e8c0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94ef97ebc2e6e8c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94ef97ebc2e6e8c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94EF97EBC2E6E8C0,
        GROUP_NAME,
        "count_rust_p_sign_p_p_94ef97ebc2e6e8c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94ef97ebc2e6e8c0)]
    fn rust_94ef97ebc2e6e8c0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94ef97ebc2e6e8c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94ef97ebc2e6e8c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94EF97EBC2E6E8C0,
        GROUP_NAME,
        "count_rust_p_sign_p_p_94ef97ebc2e6e8c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94ef97ebc2e6e8c0)]
    fn reference_94ef97ebc2e6e8c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94ef97ebc2e6e8c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4f1502098b7c6e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4F1502098B7C6E4,
        GROUP_NAME,
        "count_python_p_host_p_port_c4f1502098b7c6e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4f1502098b7c6e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4f1502098b7c6e4)]
    fn native_c4f1502098b7c6e4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4f1502098b7c6e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4f1502098b7c6e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4F1502098B7C6E4,
        GROUP_NAME,
        "count_rust_p_host_p_port_c4f1502098b7c6e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4f1502098b7c6e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4f1502098b7c6e4)]
    fn rust_c4f1502098b7c6e4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4f1502098b7c6e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4f1502098b7c6e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4F1502098B7C6E4,
        GROUP_NAME,
        "count_rust_p_host_p_port_c4f1502098b7c6e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4f1502098b7c6e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4f1502098b7c6e4)]
    fn reference_c4f1502098b7c6e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4f1502098b7c6e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1aaac66ca691f19c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AAAC66CA691F19C,
        GROUP_NAME,
        "count_python_c_cc_d_1aaac66ca691f19c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1aaac66ca691f19c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1aaac66ca691f19c)]
    fn native_1aaac66ca691f19c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1aaac66ca691f19c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1aaac66ca691f19c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AAAC66CA691F19C,
        GROUP_NAME,
        "count_rust_c_cc_d_1aaac66ca691f19c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1aaac66ca691f19c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1aaac66ca691f19c)]
    fn rust_1aaac66ca691f19c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1aaac66ca691f19c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1aaac66ca691f19c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AAAC66CA691F19C,
        GROUP_NAME,
        "count_rust_c_cc_d_1aaac66ca691f19c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1aaac66ca691f19c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1aaac66ca691f19c)]
    fn reference_1aaac66ca691f19c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1aaac66ca691f19c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c93bd3b6c819b935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C93BD3B6C819B935,
        GROUP_NAME,
        "count_python_r_rr_d_c93bd3b6c819b935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::space_run(args = (8usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::alternating(args = (10usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c93bd3b6c819b935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c93bd3b6c819b935)]
    fn native_c93bd3b6c819b935(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c93bd3b6c819b935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c93bd3b6c819b935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C93BD3B6C819B935,
        GROUP_NAME,
        "count_rust_r_rr_d_c93bd3b6c819b935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c93bd3b6c819b935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c93bd3b6c819b935)]
    fn rust_c93bd3b6c819b935(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c93bd3b6c819b935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c93bd3b6c819b935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C93BD3B6C819B935,
        GROUP_NAME,
        "count_rust_r_rr_d_c93bd3b6c819b935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c93bd3b6c819b935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c93bd3b6c819b935)]
    fn reference_c93bd3b6c819b935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c93bd3b6c819b935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5278177df9f76d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5278177DF9F76D9,
        GROUP_NAME,
        "count_python_p_dir_sunrise_sunset_f5278177df9f76d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5278177df9f76d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5278177df9f76d9)]
    fn native_f5278177df9f76d9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5278177df9f76d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5278177df9f76d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5278177DF9F76D9,
        GROUP_NAME,
        "count_rust_p_dir_sunrise_sunset_f5278177df9f76d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5278177df9f76d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5278177df9f76d9)]
    fn rust_f5278177df9f76d9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5278177df9f76d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5278177df9f76d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5278177DF9F76D9,
        GROUP_NAME,
        "count_rust_p_dir_sunrise_sunset_f5278177df9f76d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5278177df9f76d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5278177df9f76d9)]
    fn reference_f5278177df9f76d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5278177df9f76d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e20457a4fae76c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E20457A4FAE76C54,
        GROUP_NAME,
        "count_python_void_int_long_double_e20457a4fae76c54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::space_run(args = (8usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::alternating(args = (10usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e20457a4fae76c54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e20457a4fae76c54)]
    fn native_e20457a4fae76c54(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e20457a4fae76c54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e20457a4fae76c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E20457A4FAE76C54,
        GROUP_NAME,
        "count_rust_void_int_long_double_e20457a4fae76c54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e20457a4fae76c54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e20457a4fae76c54)]
    fn rust_e20457a4fae76c54(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e20457a4fae76c54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e20457a4fae76c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E20457A4FAE76C54,
        GROUP_NAME,
        "count_rust_void_int_long_double_e20457a4fae76c54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e20457a4fae76c54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e20457a4fae76c54)]
    fn reference_e20457a4fae76c54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e20457a4fae76c54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8945222761bcade2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8945222761BCADE2,
        GROUP_NAME,
        "count_python_s_0_9a_fa_8945222761bcade2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8945222761bcade2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8945222761bcade2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8945222761bcade2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8945222761bcade2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8945222761bcade2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8945222761bcade2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8945222761bcade2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8945222761bcade2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8945222761bcade2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8945222761bcade2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8945222761bcade2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8945222761bcade2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8945222761bcade2)]
    fn native_8945222761bcade2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8945222761bcade2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8945222761bcade2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8945222761BCADE2,
        GROUP_NAME,
        "count_rust_s_0_9a_fa_8945222761bcade2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8945222761bcade2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8945222761bcade2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8945222761bcade2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8945222761bcade2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8945222761bcade2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8945222761bcade2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8945222761bcade2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8945222761bcade2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8945222761bcade2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8945222761bcade2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8945222761bcade2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8945222761bcade2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8945222761bcade2)]
    fn rust_8945222761bcade2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8945222761bcade2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8945222761bcade2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8945222761BCADE2,
        GROUP_NAME,
        "count_rust_s_0_9a_fa_8945222761bcade2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8945222761bcade2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8945222761bcade2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8945222761bcade2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8945222761bcade2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8945222761bcade2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8945222761bcade2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8945222761bcade2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8945222761bcade2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8945222761bcade2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8945222761bcade2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8945222761bcade2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8945222761bcade2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8945222761bcade2)]
    fn reference_8945222761bcade2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8945222761bcade2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0916534859d41b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0916534859D41B1B,
        GROUP_NAME,
        "count_python_d_d_0916534859d41b1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0916534859d41b1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0916534859d41b1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0916534859d41b1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0916534859d41b1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0916534859d41b1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0916534859d41b1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0916534859d41b1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0916534859d41b1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0916534859d41b1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0916534859d41b1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0916534859d41b1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0916534859d41b1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0916534859d41b1b)]
    fn native_0916534859d41b1b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0916534859d41b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0916534859d41b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0916534859D41B1B, GROUP_NAME, "count_rust_d_d_0916534859d41b1b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0916534859d41b1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0916534859d41b1b)]
    fn rust_0916534859d41b1b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0916534859d41b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0916534859d41b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0916534859D41B1B,
        GROUP_NAME,
        "count_rust_d_d_0916534859d41b1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0916534859d41b1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0916534859d41b1b)]
    fn reference_0916534859d41b1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0916534859d41b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1366c932ccff757(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1366C932CCFF757,
        GROUP_NAME,
        "count_python_d_d_0_3_b1366c932ccff757"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1366c932ccff757)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1366c932ccff757)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1366c932ccff757)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1366c932ccff757)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1366c932ccff757)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1366c932ccff757)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1366c932ccff757)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1366c932ccff757)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1366c932ccff757)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1366c932ccff757)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1366c932ccff757)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1366c932ccff757)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1366c932ccff757)]
    fn native_b1366c932ccff757(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1366c932ccff757"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1366c932ccff757(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1366C932CCFF757,
        GROUP_NAME,
        "count_rust_d_d_0_3_b1366c932ccff757"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1366c932ccff757)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1366c932ccff757)]
    fn rust_b1366c932ccff757(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1366c932ccff757"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1366c932ccff757(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1366C932CCFF757,
        GROUP_NAME,
        "count_rust_d_d_0_3_b1366c932ccff757"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1366c932ccff757)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1366c932ccff757)]
    fn reference_b1366c932ccff757(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1366c932ccff757"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40779e4fe3d00398(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40779E4FE3D00398,
        GROUP_NAME,
        "count_python_pattern_40779e4fe3d00398"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::space_run(args = (8usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::alternating(args = (10usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40779e4fe3d00398)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40779e4fe3d00398)]
    fn native_40779e4fe3d00398(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40779e4fe3d00398"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40779e4fe3d00398(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40779E4FE3D00398,
        GROUP_NAME,
        "count_rust_pattern_40779e4fe3d00398"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40779e4fe3d00398)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40779e4fe3d00398)]
    fn rust_40779e4fe3d00398(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40779e4fe3d00398"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40779e4fe3d00398(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40779E4FE3D00398,
        GROUP_NAME,
        "count_rust_pattern_40779e4fe3d00398"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40779e4fe3d00398)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40779e4fe3d00398)]
    fn reference_40779e4fe3d00398(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40779e4fe3d00398"
        );
        std::hint::black_box(result)
    }
    fn setup_native_360cffd4a8deb3b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_360CFFD4A8DEB3B1,
        GROUP_NAME,
        "count_python_mg_cc_d_d_360cffd4a8deb3b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_360cffd4a8deb3b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_360cffd4a8deb3b1)]
    fn native_360cffd4a8deb3b1(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_360cffd4a8deb3b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_360cffd4a8deb3b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_360CFFD4A8DEB3B1,
        GROUP_NAME,
        "count_rust_mg_cc_d_d_360cffd4a8deb3b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_360cffd4a8deb3b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_360cffd4a8deb3b1)]
    fn rust_360cffd4a8deb3b1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_360cffd4a8deb3b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_360cffd4a8deb3b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_360CFFD4A8DEB3B1,
        GROUP_NAME,
        "count_rust_mg_cc_d_d_360cffd4a8deb3b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_360cffd4a8deb3b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_360cffd4a8deb3b1)]
    fn reference_360cffd4a8deb3b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_360cffd4a8deb3b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad2f82a277f06af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD2F82A277F06AF7,
        GROUP_NAME,
        "count_python_clang_d_d_0_ad2f82a277f06af7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad2f82a277f06af7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad2f82a277f06af7)]
    fn native_ad2f82a277f06af7(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad2f82a277f06af7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad2f82a277f06af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD2F82A277F06AF7,
        GROUP_NAME,
        "count_rust_clang_d_d_0_ad2f82a277f06af7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad2f82a277f06af7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad2f82a277f06af7)]
    fn rust_ad2f82a277f06af7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad2f82a277f06af7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad2f82a277f06af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD2F82A277F06AF7,
        GROUP_NAME,
        "count_rust_clang_d_d_0_ad2f82a277f06af7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad2f82a277f06af7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad2f82a277f06af7)]
    fn reference_ad2f82a277f06af7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad2f82a277f06af7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_edc0a6664241faf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EDC0A6664241FAF7,
        GROUP_NAME,
        "count_python_s_server_no_context_edc0a6664241faf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_edc0a6664241faf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_edc0a6664241faf7)]
    fn native_edc0a6664241faf7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_edc0a6664241faf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edc0a6664241faf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDC0A6664241FAF7,
        GROUP_NAME,
        "count_rust_s_server_no_context_edc0a6664241faf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edc0a6664241faf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edc0a6664241faf7)]
    fn rust_edc0a6664241faf7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edc0a6664241faf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edc0a6664241faf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDC0A6664241FAF7,
        GROUP_NAME,
        "count_rust_s_server_no_context_edc0a6664241faf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edc0a6664241faf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edc0a6664241faf7)]
    fn reference_edc0a6664241faf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edc0a6664241faf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afe372b489d1692e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFE372B489D1692E,
        GROUP_NAME,
        "count_python_s_a_za_z_afe372b489d1692e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afe372b489d1692e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afe372b489d1692e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afe372b489d1692e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afe372b489d1692e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afe372b489d1692e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afe372b489d1692e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afe372b489d1692e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afe372b489d1692e)]
    #[bench::space_run(args = (8usize), setup = setup_native_afe372b489d1692e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afe372b489d1692e)]
    #[bench::alternating(args = (10usize), setup = setup_native_afe372b489d1692e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afe372b489d1692e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afe372b489d1692e)]
    fn native_afe372b489d1692e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afe372b489d1692e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afe372b489d1692e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFE372B489D1692E,
        GROUP_NAME,
        "count_rust_s_a_za_z_afe372b489d1692e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afe372b489d1692e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afe372b489d1692e)]
    fn rust_afe372b489d1692e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afe372b489d1692e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afe372b489d1692e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFE372B489D1692E,
        GROUP_NAME,
        "count_rust_s_a_za_z_afe372b489d1692e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afe372b489d1692e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afe372b489d1692e)]
    fn reference_afe372b489d1692e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afe372b489d1692e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3c28f26946874c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3C28F26946874C2,
        GROUP_NAME,
        "count_python_s_d_d_s_d3c28f26946874c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3c28f26946874c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3c28f26946874c2)]
    fn native_d3c28f26946874c2(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3c28f26946874c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3c28f26946874c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3C28F26946874C2,
        GROUP_NAME,
        "count_rust_s_d_d_s_d3c28f26946874c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3c28f26946874c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3c28f26946874c2)]
    fn rust_d3c28f26946874c2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3c28f26946874c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3c28f26946874c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3C28F26946874C2,
        GROUP_NAME,
        "count_rust_s_d_d_s_d3c28f26946874c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3c28f26946874c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3c28f26946874c2)]
    fn reference_d3c28f26946874c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3c28f26946874c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acc75d3c4d9f37a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACC75D3C4D9F37A7,
        GROUP_NAME,
        "count_python_s_p_role_s_acc75d3c4d9f37a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acc75d3c4d9f37a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acc75d3c4d9f37a7)]
    fn native_acc75d3c4d9f37a7(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acc75d3c4d9f37a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acc75d3c4d9f37a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACC75D3C4D9F37A7,
        GROUP_NAME,
        "count_rust_s_p_role_s_acc75d3c4d9f37a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acc75d3c4d9f37a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acc75d3c4d9f37a7)]
    fn rust_acc75d3c4d9f37a7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acc75d3c4d9f37a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acc75d3c4d9f37a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACC75D3C4D9F37A7,
        GROUP_NAME,
        "count_rust_s_p_role_s_acc75d3c4d9f37a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acc75d3c4d9f37a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acc75d3c4d9f37a7)]
    fn reference_acc75d3c4d9f37a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acc75d3c4d9f37a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_698b06cc651e6485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_698B06CC651E6485,
        GROUP_NAME,
        "count_python_s_p_role_w_698b06cc651e6485"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_698b06cc651e6485)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_698b06cc651e6485)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_698b06cc651e6485)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_698b06cc651e6485)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_698b06cc651e6485)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_698b06cc651e6485)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_698b06cc651e6485)]
    #[bench::zero_run(args = (7usize), setup = setup_native_698b06cc651e6485)]
    #[bench::space_run(args = (8usize), setup = setup_native_698b06cc651e6485)]
    #[bench::newline_run(args = (9usize), setup = setup_native_698b06cc651e6485)]
    #[bench::alternating(args = (10usize), setup = setup_native_698b06cc651e6485)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_698b06cc651e6485)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_698b06cc651e6485)]
    fn native_698b06cc651e6485(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_698b06cc651e6485"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_698b06cc651e6485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_698B06CC651E6485,
        GROUP_NAME,
        "count_rust_s_p_role_w_698b06cc651e6485"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::space_run(args = (8usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::alternating(args = (10usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_698b06cc651e6485)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_698b06cc651e6485)]
    fn rust_698b06cc651e6485(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_698b06cc651e6485"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_698b06cc651e6485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_698B06CC651E6485,
        GROUP_NAME,
        "count_rust_s_p_role_w_698b06cc651e6485"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_698b06cc651e6485)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_698b06cc651e6485)]
    fn reference_698b06cc651e6485(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_698b06cc651e6485"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81ab18bc0dbed197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81AB18BC0DBED197,
        GROUP_NAME,
        "count_python_s_s_w_s_81ab18bc0dbed197"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::space_run(args = (8usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::alternating(args = (10usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81ab18bc0dbed197)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81ab18bc0dbed197)]
    fn native_81ab18bc0dbed197(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81ab18bc0dbed197"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81ab18bc0dbed197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81AB18BC0DBED197,
        GROUP_NAME,
        "count_rust_s_s_w_s_81ab18bc0dbed197"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81ab18bc0dbed197)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81ab18bc0dbed197)]
    fn rust_81ab18bc0dbed197(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81ab18bc0dbed197"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81ab18bc0dbed197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81AB18BC0DBED197,
        GROUP_NAME,
        "count_rust_s_s_w_s_81ab18bc0dbed197"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81ab18bc0dbed197)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81ab18bc0dbed197)]
    fn reference_81ab18bc0dbed197(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81ab18bc0dbed197"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb2c25604ca82026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB2C25604CA82026,
        GROUP_NAME,
        "count_python_s_s_w_s_fb2c25604ca82026"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb2c25604ca82026)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb2c25604ca82026)]
    fn native_fb2c25604ca82026(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb2c25604ca82026"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb2c25604ca82026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB2C25604CA82026,
        GROUP_NAME,
        "count_rust_s_s_w_s_fb2c25604ca82026"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb2c25604ca82026)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb2c25604ca82026)]
    fn rust_fb2c25604ca82026(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb2c25604ca82026"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb2c25604ca82026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB2C25604CA82026,
        GROUP_NAME,
        "count_rust_s_s_w_s_fb2c25604ca82026"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb2c25604ca82026)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb2c25604ca82026)]
    fn reference_fb2c25604ca82026(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb2c25604ca82026"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10808869193b723e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10808869193B723E,
        GROUP_NAME,
        "count_python_s_s_w_s_10808869193b723e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10808869193b723e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10808869193b723e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10808869193b723e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10808869193b723e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10808869193b723e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10808869193b723e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10808869193b723e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10808869193b723e)]
    #[bench::space_run(args = (8usize), setup = setup_native_10808869193b723e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10808869193b723e)]
    #[bench::alternating(args = (10usize), setup = setup_native_10808869193b723e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10808869193b723e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10808869193b723e)]
    fn native_10808869193b723e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10808869193b723e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10808869193b723e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10808869193B723E,
        GROUP_NAME,
        "count_rust_s_s_w_s_10808869193b723e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10808869193b723e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10808869193b723e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10808869193b723e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10808869193b723e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10808869193b723e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10808869193b723e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10808869193b723e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10808869193b723e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10808869193b723e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10808869193b723e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10808869193b723e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10808869193b723e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10808869193b723e)]
    fn rust_10808869193b723e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10808869193b723e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10808869193b723e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10808869193B723E,
        GROUP_NAME,
        "count_rust_s_s_w_s_10808869193b723e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10808869193b723e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10808869193b723e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10808869193b723e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10808869193b723e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10808869193b723e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10808869193b723e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10808869193b723e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10808869193b723e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10808869193b723e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10808869193b723e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10808869193b723e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10808869193b723e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10808869193b723e)]
    fn reference_10808869193b723e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10808869193b723e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c518fc2cd4ca3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0C518FC2CD4CA3C5, GROUP_NAME, "count_python_s_0c518fc2cd4ca3c5")]
    #[bench::empty(args = (0usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c518fc2cd4ca3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c518fc2cd4ca3c5)]
    fn native_0c518fc2cd4ca3c5(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c518fc2cd4ca3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c518fc2cd4ca3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0C518FC2CD4CA3C5, GROUP_NAME, "count_rust_s_0c518fc2cd4ca3c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c518fc2cd4ca3c5)]
    fn rust_0c518fc2cd4ca3c5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c518fc2cd4ca3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c518fc2cd4ca3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C518FC2CD4CA3C5,
        GROUP_NAME,
        "count_rust_s_0c518fc2cd4ca3c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c518fc2cd4ca3c5)]
    fn reference_0c518fc2cd4ca3c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c518fc2cd4ca3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d200c1f08f5f5ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D200C1F08F5F5CE,
        GROUP_NAME,
        "count_python_s_s_p_label_3d200c1f08f5f5ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d200c1f08f5f5ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d200c1f08f5f5ce)]
    fn native_3d200c1f08f5f5ce(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d200c1f08f5f5ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d200c1f08f5f5ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D200C1F08F5F5CE,
        GROUP_NAME,
        "count_rust_s_s_p_label_3d200c1f08f5f5ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d200c1f08f5f5ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d200c1f08f5f5ce)]
    fn rust_3d200c1f08f5f5ce(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d200c1f08f5f5ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d200c1f08f5f5ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D200C1F08F5F5CE,
        GROUP_NAME,
        "count_rust_s_s_p_label_3d200c1f08f5f5ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d200c1f08f5f5ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d200c1f08f5f5ce)]
    fn reference_3d200c1f08f5f5ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d200c1f08f5f5ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_adac98d5914b1cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADAC98D5914B1CD0,
        GROUP_NAME,
        "count_python_s_s_p_timestamp_adac98d5914b1cd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_adac98d5914b1cd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_adac98d5914b1cd0)]
    fn native_adac98d5914b1cd0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_adac98d5914b1cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adac98d5914b1cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADAC98D5914B1CD0,
        GROUP_NAME,
        "count_rust_s_s_p_timestamp_adac98d5914b1cd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adac98d5914b1cd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adac98d5914b1cd0)]
    fn rust_adac98d5914b1cd0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adac98d5914b1cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adac98d5914b1cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADAC98D5914B1CD0,
        GROUP_NAME,
        "count_rust_s_s_p_timestamp_adac98d5914b1cd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adac98d5914b1cd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adac98d5914b1cd0)]
    fn reference_adac98d5914b1cd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adac98d5914b1cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c043ff747204469b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C043FF747204469B,
        GROUP_NAME,
        "count_python_s_s_c043ff747204469b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c043ff747204469b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c043ff747204469b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c043ff747204469b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c043ff747204469b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c043ff747204469b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c043ff747204469b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c043ff747204469b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c043ff747204469b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c043ff747204469b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c043ff747204469b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c043ff747204469b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c043ff747204469b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c043ff747204469b)]
    fn native_c043ff747204469b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c043ff747204469b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c043ff747204469b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C043FF747204469B, GROUP_NAME, "count_rust_s_s_c043ff747204469b")]
    #[bench::empty(args = (0usize), setup = setup_rust_c043ff747204469b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c043ff747204469b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c043ff747204469b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c043ff747204469b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c043ff747204469b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c043ff747204469b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c043ff747204469b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c043ff747204469b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c043ff747204469b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c043ff747204469b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c043ff747204469b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c043ff747204469b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c043ff747204469b)]
    fn rust_c043ff747204469b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c043ff747204469b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c043ff747204469b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C043FF747204469B,
        GROUP_NAME,
        "count_rust_s_s_c043ff747204469b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c043ff747204469b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c043ff747204469b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c043ff747204469b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c043ff747204469b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c043ff747204469b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c043ff747204469b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c043ff747204469b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c043ff747204469b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c043ff747204469b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c043ff747204469b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c043ff747204469b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c043ff747204469b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c043ff747204469b)]
    fn reference_c043ff747204469b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c043ff747204469b"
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
                criterion::BenchmarkId::new(NATIVE_8CF29711964773C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cf29711964773c4(regime);
                    bencher.iter(|| native_8cf29711964773c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CF29711964773C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cf29711964773c4(regime);
                    bencher.iter(|| rust_8cf29711964773c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CF29711964773C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cf29711964773c4(regime);
                    bencher.iter(|| reference_8cf29711964773c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_960DED6806765B27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_960ded6806765b27(regime);
                    bencher.iter(|| native_960ded6806765b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_960DED6806765B27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_960ded6806765b27(regime);
                    bencher.iter(|| rust_960ded6806765b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_960DED6806765B27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_960ded6806765b27(regime);
                    bencher.iter(|| reference_960ded6806765b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C807429757D8533.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c807429757d8533(regime);
                    bencher.iter(|| native_4c807429757d8533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C807429757D8533.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c807429757d8533(regime);
                    bencher.iter(|| rust_4c807429757d8533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C807429757D8533.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c807429757d8533(regime);
                    bencher.iter(|| reference_4c807429757d8533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B4D7D5BFE254B5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b4d7d5bfe254b5a(regime);
                    bencher.iter(|| native_2b4d7d5bfe254b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B4D7D5BFE254B5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b4d7d5bfe254b5a(regime);
                    bencher.iter(|| rust_2b4d7d5bfe254b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B4D7D5BFE254B5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b4d7d5bfe254b5a(regime);
                    bencher.iter(|| reference_2b4d7d5bfe254b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EC612625A88F55C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ec612625a88f55c(regime);
                    bencher.iter(|| native_5ec612625a88f55c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EC612625A88F55C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ec612625a88f55c(regime);
                    bencher.iter(|| rust_5ec612625a88f55c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EC612625A88F55C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ec612625a88f55c(regime);
                    bencher.iter(|| reference_5ec612625a88f55c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7DBB2F63D89B25E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7dbb2f63d89b25e(regime);
                    bencher.iter(|| native_a7dbb2f63d89b25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7DBB2F63D89B25E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7dbb2f63d89b25e(regime);
                    bencher.iter(|| rust_a7dbb2f63d89b25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7DBB2F63D89B25E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7dbb2f63d89b25e(regime);
                    bencher.iter(|| reference_a7dbb2f63d89b25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B0C699351DBD8DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b0c699351dbd8dc(regime);
                    bencher.iter(|| native_0b0c699351dbd8dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B0C699351DBD8DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b0c699351dbd8dc(regime);
                    bencher.iter(|| rust_0b0c699351dbd8dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B0C699351DBD8DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b0c699351dbd8dc(regime);
                    bencher.iter(|| reference_0b0c699351dbd8dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_032010DD92323F1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_032010dd92323f1d(regime);
                    bencher.iter(|| native_032010dd92323f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_032010DD92323F1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_032010dd92323f1d(regime);
                    bencher.iter(|| rust_032010dd92323f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_032010DD92323F1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_032010dd92323f1d(regime);
                    bencher.iter(|| reference_032010dd92323f1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94EF97EBC2E6E8C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94ef97ebc2e6e8c0(regime);
                    bencher.iter(|| native_94ef97ebc2e6e8c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94EF97EBC2E6E8C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94ef97ebc2e6e8c0(regime);
                    bencher.iter(|| rust_94ef97ebc2e6e8c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94EF97EBC2E6E8C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94ef97ebc2e6e8c0(regime);
                    bencher.iter(|| reference_94ef97ebc2e6e8c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4F1502098B7C6E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4f1502098b7c6e4(regime);
                    bencher.iter(|| native_c4f1502098b7c6e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4F1502098B7C6E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4f1502098b7c6e4(regime);
                    bencher.iter(|| rust_c4f1502098b7c6e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4F1502098B7C6E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4f1502098b7c6e4(regime);
                    bencher.iter(|| reference_c4f1502098b7c6e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AAAC66CA691F19C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1aaac66ca691f19c(regime);
                    bencher.iter(|| native_1aaac66ca691f19c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AAAC66CA691F19C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1aaac66ca691f19c(regime);
                    bencher.iter(|| rust_1aaac66ca691f19c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AAAC66CA691F19C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1aaac66ca691f19c(regime);
                    bencher.iter(|| reference_1aaac66ca691f19c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C93BD3B6C819B935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c93bd3b6c819b935(regime);
                    bencher.iter(|| native_c93bd3b6c819b935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C93BD3B6C819B935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c93bd3b6c819b935(regime);
                    bencher.iter(|| rust_c93bd3b6c819b935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C93BD3B6C819B935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c93bd3b6c819b935(regime);
                    bencher.iter(|| reference_c93bd3b6c819b935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5278177DF9F76D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5278177df9f76d9(regime);
                    bencher.iter(|| native_f5278177df9f76d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5278177DF9F76D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5278177df9f76d9(regime);
                    bencher.iter(|| rust_f5278177df9f76d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5278177DF9F76D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5278177df9f76d9(regime);
                    bencher.iter(|| reference_f5278177df9f76d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E20457A4FAE76C54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e20457a4fae76c54(regime);
                    bencher.iter(|| native_e20457a4fae76c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E20457A4FAE76C54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e20457a4fae76c54(regime);
                    bencher.iter(|| rust_e20457a4fae76c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E20457A4FAE76C54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e20457a4fae76c54(regime);
                    bencher.iter(|| reference_e20457a4fae76c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8945222761BCADE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8945222761bcade2(regime);
                    bencher.iter(|| native_8945222761bcade2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8945222761BCADE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8945222761bcade2(regime);
                    bencher.iter(|| rust_8945222761bcade2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8945222761BCADE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8945222761bcade2(regime);
                    bencher.iter(|| reference_8945222761bcade2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0916534859D41B1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0916534859d41b1b(regime);
                    bencher.iter(|| native_0916534859d41b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0916534859D41B1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0916534859d41b1b(regime);
                    bencher.iter(|| rust_0916534859d41b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0916534859D41B1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0916534859d41b1b(regime);
                    bencher.iter(|| reference_0916534859d41b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1366C932CCFF757.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1366c932ccff757(regime);
                    bencher.iter(|| native_b1366c932ccff757(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1366C932CCFF757.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1366c932ccff757(regime);
                    bencher.iter(|| rust_b1366c932ccff757(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1366C932CCFF757.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1366c932ccff757(regime);
                    bencher.iter(|| reference_b1366c932ccff757(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40779E4FE3D00398.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40779e4fe3d00398(regime);
                    bencher.iter(|| native_40779e4fe3d00398(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40779E4FE3D00398.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40779e4fe3d00398(regime);
                    bencher.iter(|| rust_40779e4fe3d00398(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40779E4FE3D00398.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40779e4fe3d00398(regime);
                    bencher.iter(|| reference_40779e4fe3d00398(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_360CFFD4A8DEB3B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_360cffd4a8deb3b1(regime);
                    bencher.iter(|| native_360cffd4a8deb3b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_360CFFD4A8DEB3B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_360cffd4a8deb3b1(regime);
                    bencher.iter(|| rust_360cffd4a8deb3b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_360CFFD4A8DEB3B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_360cffd4a8deb3b1(regime);
                    bencher.iter(|| reference_360cffd4a8deb3b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD2F82A277F06AF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad2f82a277f06af7(regime);
                    bencher.iter(|| native_ad2f82a277f06af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD2F82A277F06AF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad2f82a277f06af7(regime);
                    bencher.iter(|| rust_ad2f82a277f06af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD2F82A277F06AF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad2f82a277f06af7(regime);
                    bencher.iter(|| reference_ad2f82a277f06af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDC0A6664241FAF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_edc0a6664241faf7(regime);
                    bencher.iter(|| native_edc0a6664241faf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDC0A6664241FAF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edc0a6664241faf7(regime);
                    bencher.iter(|| rust_edc0a6664241faf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDC0A6664241FAF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edc0a6664241faf7(regime);
                    bencher.iter(|| reference_edc0a6664241faf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFE372B489D1692E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afe372b489d1692e(regime);
                    bencher.iter(|| native_afe372b489d1692e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFE372B489D1692E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afe372b489d1692e(regime);
                    bencher.iter(|| rust_afe372b489d1692e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFE372B489D1692E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afe372b489d1692e(regime);
                    bencher.iter(|| reference_afe372b489d1692e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3C28F26946874C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3c28f26946874c2(regime);
                    bencher.iter(|| native_d3c28f26946874c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3C28F26946874C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3c28f26946874c2(regime);
                    bencher.iter(|| rust_d3c28f26946874c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3C28F26946874C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3c28f26946874c2(regime);
                    bencher.iter(|| reference_d3c28f26946874c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACC75D3C4D9F37A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acc75d3c4d9f37a7(regime);
                    bencher.iter(|| native_acc75d3c4d9f37a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACC75D3C4D9F37A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acc75d3c4d9f37a7(regime);
                    bencher.iter(|| rust_acc75d3c4d9f37a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACC75D3C4D9F37A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acc75d3c4d9f37a7(regime);
                    bencher.iter(|| reference_acc75d3c4d9f37a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_698B06CC651E6485.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_698b06cc651e6485(regime);
                    bencher.iter(|| native_698b06cc651e6485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_698B06CC651E6485.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_698b06cc651e6485(regime);
                    bencher.iter(|| rust_698b06cc651e6485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_698B06CC651E6485.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_698b06cc651e6485(regime);
                    bencher.iter(|| reference_698b06cc651e6485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81AB18BC0DBED197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81ab18bc0dbed197(regime);
                    bencher.iter(|| native_81ab18bc0dbed197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81AB18BC0DBED197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81ab18bc0dbed197(regime);
                    bencher.iter(|| rust_81ab18bc0dbed197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81AB18BC0DBED197.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81ab18bc0dbed197(regime);
                    bencher.iter(|| reference_81ab18bc0dbed197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB2C25604CA82026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb2c25604ca82026(regime);
                    bencher.iter(|| native_fb2c25604ca82026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB2C25604CA82026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb2c25604ca82026(regime);
                    bencher.iter(|| rust_fb2c25604ca82026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB2C25604CA82026.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb2c25604ca82026(regime);
                    bencher.iter(|| reference_fb2c25604ca82026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10808869193B723E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10808869193b723e(regime);
                    bencher.iter(|| native_10808869193b723e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10808869193B723E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10808869193b723e(regime);
                    bencher.iter(|| rust_10808869193b723e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10808869193B723E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10808869193b723e(regime);
                    bencher.iter(|| reference_10808869193b723e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C518FC2CD4CA3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c518fc2cd4ca3c5(regime);
                    bencher.iter(|| native_0c518fc2cd4ca3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C518FC2CD4CA3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c518fc2cd4ca3c5(regime);
                    bencher.iter(|| rust_0c518fc2cd4ca3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C518FC2CD4CA3C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c518fc2cd4ca3c5(regime);
                    bencher.iter(|| reference_0c518fc2cd4ca3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D200C1F08F5F5CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d200c1f08f5f5ce(regime);
                    bencher.iter(|| native_3d200c1f08f5f5ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D200C1F08F5F5CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d200c1f08f5f5ce(regime);
                    bencher.iter(|| rust_3d200c1f08f5f5ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D200C1F08F5F5CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d200c1f08f5f5ce(regime);
                    bencher.iter(|| reference_3d200c1f08f5f5ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADAC98D5914B1CD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_adac98d5914b1cd0(regime);
                    bencher.iter(|| native_adac98d5914b1cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADAC98D5914B1CD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adac98d5914b1cd0(regime);
                    bencher.iter(|| rust_adac98d5914b1cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADAC98D5914B1CD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adac98d5914b1cd0(regime);
                    bencher.iter(|| reference_adac98d5914b1cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C043FF747204469B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c043ff747204469b(regime);
                    bencher.iter(|| native_c043ff747204469b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C043FF747204469B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c043ff747204469b(regime);
                    bencher.iter(|| rust_c043ff747204469b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C043FF747204469B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c043ff747204469b(regime);
                    bencher.iter(|| reference_c043ff747204469b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8CF29711964773C4 , RUST_8CF29711964773C4 , REFERENCE_8CF29711964773C4 , NATIVE_960DED6806765B27 , RUST_960DED6806765B27 , REFERENCE_960DED6806765B27 , NATIVE_4C807429757D8533 , RUST_4C807429757D8533 , REFERENCE_4C807429757D8533 , NATIVE_2B4D7D5BFE254B5A , RUST_2B4D7D5BFE254B5A , REFERENCE_2B4D7D5BFE254B5A , NATIVE_5EC612625A88F55C , RUST_5EC612625A88F55C , REFERENCE_5EC612625A88F55C , NATIVE_A7DBB2F63D89B25E , RUST_A7DBB2F63D89B25E , REFERENCE_A7DBB2F63D89B25E , NATIVE_0B0C699351DBD8DC , RUST_0B0C699351DBD8DC , REFERENCE_0B0C699351DBD8DC , NATIVE_032010DD92323F1D , RUST_032010DD92323F1D , REFERENCE_032010DD92323F1D , NATIVE_94EF97EBC2E6E8C0 , RUST_94EF97EBC2E6E8C0 , REFERENCE_94EF97EBC2E6E8C0 , NATIVE_C4F1502098B7C6E4 , RUST_C4F1502098B7C6E4 , REFERENCE_C4F1502098B7C6E4 , NATIVE_1AAAC66CA691F19C , RUST_1AAAC66CA691F19C , REFERENCE_1AAAC66CA691F19C , NATIVE_C93BD3B6C819B935 , RUST_C93BD3B6C819B935 , REFERENCE_C93BD3B6C819B935 , NATIVE_F5278177DF9F76D9 , RUST_F5278177DF9F76D9 , REFERENCE_F5278177DF9F76D9 , NATIVE_E20457A4FAE76C54 , RUST_E20457A4FAE76C54 , REFERENCE_E20457A4FAE76C54 , NATIVE_8945222761BCADE2 , RUST_8945222761BCADE2 , REFERENCE_8945222761BCADE2 , NATIVE_0916534859D41B1B , RUST_0916534859D41B1B , REFERENCE_0916534859D41B1B , NATIVE_B1366C932CCFF757 , RUST_B1366C932CCFF757 , REFERENCE_B1366C932CCFF757 , NATIVE_40779E4FE3D00398 , RUST_40779E4FE3D00398 , REFERENCE_40779E4FE3D00398 , NATIVE_360CFFD4A8DEB3B1 , RUST_360CFFD4A8DEB3B1 , REFERENCE_360CFFD4A8DEB3B1 , NATIVE_AD2F82A277F06AF7 , RUST_AD2F82A277F06AF7 , REFERENCE_AD2F82A277F06AF7 , NATIVE_EDC0A6664241FAF7 , RUST_EDC0A6664241FAF7 , REFERENCE_EDC0A6664241FAF7 , NATIVE_AFE372B489D1692E , RUST_AFE372B489D1692E , REFERENCE_AFE372B489D1692E , NATIVE_D3C28F26946874C2 , RUST_D3C28F26946874C2 , REFERENCE_D3C28F26946874C2 , NATIVE_ACC75D3C4D9F37A7 , RUST_ACC75D3C4D9F37A7 , REFERENCE_ACC75D3C4D9F37A7 , NATIVE_698B06CC651E6485 , RUST_698B06CC651E6485 , REFERENCE_698B06CC651E6485 , NATIVE_81AB18BC0DBED197 , RUST_81AB18BC0DBED197 , REFERENCE_81AB18BC0DBED197 , NATIVE_FB2C25604CA82026 , RUST_FB2C25604CA82026 , REFERENCE_FB2C25604CA82026 , NATIVE_10808869193B723E , RUST_10808869193B723E , REFERENCE_10808869193B723E , NATIVE_0C518FC2CD4CA3C5 , RUST_0C518FC2CD4CA3C5 , REFERENCE_0C518FC2CD4CA3C5 , NATIVE_3D200C1F08F5F5CE , RUST_3D200C1F08F5F5CE , REFERENCE_3D200C1F08F5F5CE , NATIVE_ADAC98D5914B1CD0 , RUST_ADAC98D5914B1CD0 , REFERENCE_ADAC98D5914B1CD0 , NATIVE_C043FF747204469B , RUST_C043FF747204469B , REFERENCE_C043FF747204469B] , } , } ,);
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
