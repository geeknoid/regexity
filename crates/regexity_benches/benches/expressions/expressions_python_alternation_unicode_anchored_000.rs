//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_anchored_000";
regexity::regex!(Native0, "(.*?(?:\\r\\n|\\n|\\r|$))", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(.*?(?:\\r\\n|\\n|\\r|$))", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(.*(\\s+|\\*))(\\w+)$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(.*(\\s+|\\*))(\\w+)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?P<name>.*\\.ffn_(?P<w>gate|down|up)_exps)\\.weight$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?P<name>.*\\.ffn_(?P<w>gate|down|up)_exps)\\.weight$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(C1?[0-9]?)\\s*&\\s*[^&]+&\\s*(declare|check|verify|license)\\b",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(C1?[0-9]?)\\s*&\\s*[^&]+&\\s*(declare|check|verify|license)\\b",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "((?:^|[^%])(?:%%)*)%([CFGY])", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "((?:^|[^%])(?:%%)*)%([CFGY])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\w+)[-_](release|version)$", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\w+)[-_](release|version)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(^|\\s+)#.*$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(^|\\s+)#.*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?i)(^|/)(readme|changelog|license|contributing)\\b",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?i)(^|/)(readme|changelog|license|contributing)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([^&]|^)(&[A-Za-z])", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([^&]|^)(&[A-Za-z])", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(\\W|^)[bB]([rR]?[\\'\\\"])", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(\\W|^)[bB]([rR]?[\\'\\\"])", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(\\W|^)[uU]([rR]?[\\'\\\"])", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(\\W|^)[uU]([rR]?[\\'\\\"])", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(\\n|\\A)((     (\\$|\\*))|)\\s*(subroutine|function)\\b",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(\\n|\\A)((     (\\$|\\*))|)\\s*(subroutine|function)\\b",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(\\n|\\A)\\s*include\\s*['\\\"](?P<name>[\\w\\d./\\\\]+\\.src)['\\\"]",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(\\n|\\A)\\s*include\\s*['\\\"](?P<name>[\\w\\d./\\\\]+\\.src)['\\\"]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(\\n|\\A)#include\\s*['\\\"](?P<name>[\\w\\d./\\\\]+[.]src)['\\\"]",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(\\n|\\A)#include\\s*['\\\"](?P<name>[\\w\\d./\\\\]+[.]src)['\\\"]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?P<namever>(?P<name>.+?)-(?P<ver>\\d[^-]*?))(\\.sdist)?\\.(?P<format>(zip|tar(\\.(gz|bz2|xz|Z))?))$",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?P<namever>(?P<name>.+?)-(?P<ver>\\d[^-]*?))(\\.sdist)?\\.(?P<format>(zip|tar(\\.(gz|bz2|xz|Z))?))$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)\\s*)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)\\s*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(C(?:[1-9]|1[0-6]))\\s*&\\s*(.*?)\\s*&\\s*(.*?)\\s*\\\\\\\\",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(C(?:[1-9]|1[0-6]))\\s*&\\s*(.*?)\\s*&\\s*(.*?)\\s*\\\\\\\\",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(S(?:[1-9]|1[0-6]))\\s*&\\s*([^&]*?)\\s*&\\s*([^&]*?)\\s*&\\s*([^&]*?)\\s*&\\s*(.*?)\\s*\\\\\\\\",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(S(?:[1-9]|1[0-6]))\\s*&\\s*([^&]*?)\\s*&\\s*([^&]*?)\\s*&\\s*([^&]*?)\\s*&\\s*(.*?)\\s*\\\\\\\\",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\*|\\+|\\-)(\\s+\\S|\\s*$)", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\*|\\+|\\-)(\\s+\\S|\\s*$)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^([^><=!: ]+)((?:>=|<=|>|<|!=|~=|~|\\^).*)$",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^([^><=!: ]+)((?:>=|<=|>|<|!=|~=|~|\\^).*)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(.+)(\\+\\+)(-.+|)$", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(.+)(\\+\\+)(-.+|)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(.*?)([mts]e|l[aeo]s?|n?os)$", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(.*?)([mts]e|l[aeo]s?|n?os)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(\\s*)(\\S.*|)$", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\s*)(\\S.*|)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^((\\-*\\[[^\\]]*\\])|[^\\/\\s]+):$",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^((\\-*\\[[^\\]]*\\])|[^\\/\\s]+):$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^((<=?)|(>=?)|={2,3}|[~!]=|in|not\\s+in)\\s*",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^((<=?)|(>=?)|={2,3}|[~!]=|in|not\\s+in)\\s*",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?P<coeff>(\\d+)|(\\d+\\.\\d+))[ ]*\\*[ ]*WORKER_REPORT_INTERVAL$",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?P<coeff>(\\d+)|(\\d+\\.\\d+))[ ]*\\*[ ]*WORKER_REPORT_INTERVAL$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(\\s*$|\\d{2}:\\d{2}:\\d{2}\\s+(DEBUG|INFO|WARN|ERROR)|error copy_from_process|Cloned \\d+ fds|\\[\\d+\\] child \\d+ created|parent \\d+ created child \\d+|child \\d+ exited|child \\d+ killed|open\\(|close\\(|read\\(\\d+,|write\\(\\d+,|syscall\\d+\\(|\\[err\\])",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(\\s*$|\\d{2}:\\d{2}:\\d{2}\\s+(DEBUG|INFO|WARN|ERROR)|error copy_from_process|Cloned \\d+ fds|\\[\\d+\\] child \\d+ created|parent \\d+ created child \\d+|child \\d+ exited|child \\d+ killed|open\\(|close\\(|read\\(\\d+,|write\\(\\d+,|syscall\\d+\\(|\\[err\\])",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(.*, |)([a-zA-Z0-9_*]+)\\s*=\\s*",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(.*, |)([a-zA-Z0-9_*]+)\\s*=\\s*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(\\\".*\\\"|\\'.*\\'|[^\\{\\}%,\\s]*)\\s+(.+)$",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(\\\".*\\\"|\\'.*\\'|[^\\{\\}%,\\s]*)\\s+(.+)$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(<=?|>=?|={2,3}|[~!]=)\\s*", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(<=?|>=?|={2,3}|[~!]=)\\s*", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^([ ]{4}|\\t)(\\s*)(?P<value>.*)",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^([ ]{4}|\\t)(\\s*)(?P<value>.*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 666usize,
        id: "0f224cd6f09c4713",
        pattern: "(.*?(?:\\r\\n|\\n|\\r|$))",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/black/output.py#L60",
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
        index: 632usize,
        id: "2d81b7271db2c4c8",
        pattern: "(.*(\\s+|\\*))(\\w+)$",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_core/code_generators/genapi.py#L200",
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
        index: 1405usize,
        id: "6be3f434a52a5c3f",
        pattern: "(?P<name>.*\\.ffn_(?P<w>gate|down|up)_exps)\\.weight$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L121",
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
        index: 15454usize,
        id: "a14c89f2ffcec009",
        pattern: "(C1?[0-9]?)\\s*&\\s*[^&]+&\\s*(declare|check|verify|license)\\b",
        engine: "Python re",
        url: "https://github.com/elliottower/evaluation-warrant-paper/blob/c3d9366bf766047eed6776bf6b96cea2baabd014/tools/verify_scope_scorecards.py#L138",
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
        index: 566usize,
        id: "8b750679aeed950c",
        pattern: "((?:^|[^%])(?:%%)*)%([CFGY])",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/utils/formats.py#L269",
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
        index: 2860usize,
        id: "235c0323243c5fee",
        pattern: "(\\w+)[-_](release|version)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/distro/_distro.py#L127",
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
        index: 2975usize,
        id: "aa536860c5f1dd9b",
        pattern: "(^|\\s+)#.*$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/req/req_file.py#L41",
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
        index: 15049usize,
        id: "0ac4be549420a98a",
        pattern: "(?i)(^|/)(readme|changelog|license|contributing)\\b",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_tools.py#L1425",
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
        index: 15402usize,
        id: "260a0c8fdf88ddc1",
        pattern: "([^&]|^)(&[A-Za-z])",
        engine: "Python re",
        url: "https://github.com/nwjs/chromium.src/blob/ff3a0fee33accb70b2ad36a27eb5e6dd7c4a7a06/tools/grit/grit/shortcuts.py#L18",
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
        index: 2675usize,
        id: "38cf0ef2a3d34646",
        pattern: "(\\W|^)[bB]([rR]?[\\'\\\"])",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/doctest.py#L596",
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
        index: 2676usize,
        id: "9aa8398329dc2f44",
        pattern: "(\\W|^)[uU]([rR]?[\\'\\\"])",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/doctest.py#L595",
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
        index: 2802usize,
        id: "a53b932ec4f1d416",
        pattern: "(\\n|\\A)((     (\\$|\\*))|)\\s*(subroutine|function)\\b",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L51",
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
        index: 2803usize,
        id: "f7b7ad8fa0ebe64f",
        pattern: "(\\n|\\A)\\s*include\\s*['\\\"](?P<name>[\\w\\d./\\\\]+\\.src)['\\\"]",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L211",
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
        index: 2801usize,
        id: "1786775cb7ef25c3",
        pattern: "(\\n|\\A)#include\\s*['\\\"](?P<name>[\\w\\d./\\\\]+[.]src)['\\\"]",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/conv_template.py#L265",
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
        index: 9493usize,
        id: "ef0dafc0c1ee8e53",
        pattern: "^(?P<namever>(?P<name>.+?)-(?P<ver>\\d[^-]*?))(\\.sdist)?\\.(?P<format>(zip|tar(\\.(gz|bz2|xz|Z))?))$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/patterns.py#L16",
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
        index: 15375usize,
        id: "a2726fb9d7435c47",
        pattern: "^(([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)\\s*)",
        engine: "Python re",
        url: "https://github.com/Narayan201120/promptops/blob/3e0b002bfa22ec79e006cf943e4103abf69334e9/backend/.venv/Lib/site-packages/prompt_toolkit/document.py#L28",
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
        index: 15451usize,
        id: "bbd7e5f67b3325eb",
        pattern: "^(C(?:[1-9]|1[0-6]))\\s*&\\s*(.*?)\\s*&\\s*(.*?)\\s*\\\\\\\\",
        engine: "Python re",
        url: "https://github.com/elliottower/evaluation-warrant-paper/blob/c3d9366bf766047eed6776bf6b96cea2baabd014/tools/verify_scope_scorecards.py#L36",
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
        index: 15450usize,
        id: "985061ca0f952105",
        pattern: "^(S(?:[1-9]|1[0-6]))\\s*&\\s*([^&]*?)\\s*&\\s*([^&]*?)\\s*&\\s*([^&]*?)\\s*&\\s*(.*?)\\s*\\\\\\\\",
        engine: "Python re",
        url: "https://github.com/elliottower/evaluation-warrant-paper/blob/c3d9366bf766047eed6776bf6b96cea2baabd014/tools/verify_scope_scorecards.py#L35",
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
        index: 9887usize,
        id: "21f68daeb9e56741",
        pattern: "^(\\*|\\+|\\-)(\\s+\\S|\\s*$)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L41",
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
        index: 9799usize,
        id: "8404633995542a25",
        pattern: "^([^><=!: ]+)((?:>=|<=|>|<|!=|~=|~|\\^).*)$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/dependency_specification.py#L208",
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
        index: 15111usize,
        id: "997256a45eb2d445",
        pattern: "^(.+)(\\+\\+)(-.+|)$",
        engine: "Python re",
        url: "https://github.com/Kaz205/clang-releases/blob/521d7a79531a35ffe01b2118051ad976c7b1e2f5/lib/libscanbuild/compilation.py#L134",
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
        index: 8883usize,
        id: "da0b4f08b2853f4d",
        pattern: "^(.*?)([mts]e|l[aeo]s?|n?os)$",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/lang/es/lemmatizer.py#L403",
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
        index: 10039usize,
        id: "f6790ab676de00c5",
        pattern: "^(\\s*)(\\S.*|)$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/black/comments.py#L102",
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
        index: 15426usize,
        id: "7a6af848fd734b44",
        pattern: "^((\\-*\\[[^\\]]*\\])|[^\\/\\s]+):$",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L115",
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
        index: 8762usize,
        id: "c00c9f4cce14d4fa",
        pattern: "^((<=?)|(>=?)|={2,3}|[~!]=|in|not\\s+in)\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L47",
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
        index: 9480usize,
        id: "694d0641bc5e8774",
        pattern: "^(?P<coeff>(\\d+)|(\\d+\\.\\d+))[ ]*\\*[ ]*WORKER_REPORT_INTERVAL$",
        engine: "Python re",
        url: "https://github.com/locustio/locust/blob/d2a37f6b61600e5646eac61e4263081948c1b6c2/locust/runners.py#L865",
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
        index: 14972usize,
        id: "b561941b549bc6dc",
        pattern: "^(\\s*$|\\d{2}:\\d{2}:\\d{2}\\s+(DEBUG|INFO|WARN|ERROR)|error copy_from_process|Cloned \\d+ fds|\\[\\d+\\] child \\d+ created|parent \\d+ created child \\d+|child \\d+ exited|child \\d+ killed|open\\(|close\\(|read\\(\\d+,|write\\(\\d+,|syscall\\d+\\(|\\[err\\])",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L41",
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
        index: 8871usize,
        id: "986e07e7d980b800",
        pattern: "^(.*, |)([a-zA-Z0-9_*]+)\\s*=\\s*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/__init__.py#L491",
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
        index: 9878usize,
        id: "39b7ef6d0028fb4e",
        pattern: "^(\\\".*\\\"|\\'.*\\'|[^\\{\\}%,\\s]*)\\s+(.+)$",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_arff.py#L165",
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
        index: 8980usize,
        id: "e01dc8416c376b15",
        pattern: "^(<=?|>=?|={2,3}|[~!]=)\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L46",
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
        index: 15374usize,
        id: "896a32ae6423dfbd",
        pattern: "^([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)",
        engine: "Python re",
        url: "https://github.com/Narayan201120/promptops/blob/3e0b002bfa22ec79e006cf943e4103abf69334e9/backend/.venv/Lib/site-packages/prompt_toolkit/document.py#L27",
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
        index: 9614usize,
        id: "3744f29ab0e0dcbf",
        pattern: "^([ ]{4}|\\t)(\\s*)(?P<value>.*)",
        engine: "Python re",
        url: "https://github.com/mkdocs/mkdocs/blob/2862536793b3c67d9d83c33e0dd6d50a791928f8/mkdocs/utils/meta.py#L53",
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
    fn setup_native_0f224cd6f09c4713(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F224CD6F09C4713,
        GROUP_NAME,
        "count_python_r_n_n_r_0f224cd6f09c4713"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f224cd6f09c4713)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f224cd6f09c4713)]
    fn native_0f224cd6f09c4713(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f224cd6f09c4713"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f224cd6f09c4713(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F224CD6F09C4713,
        GROUP_NAME,
        "count_rust_r_n_n_r_0f224cd6f09c4713"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f224cd6f09c4713)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f224cd6f09c4713)]
    fn rust_0f224cd6f09c4713(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f224cd6f09c4713"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f224cd6f09c4713(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F224CD6F09C4713,
        GROUP_NAME,
        "count_rust_r_n_n_r_0f224cd6f09c4713"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f224cd6f09c4713)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f224cd6f09c4713)]
    fn reference_0f224cd6f09c4713(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f224cd6f09c4713"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d81b7271db2c4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D81B7271DB2C4C8,
        GROUP_NAME,
        "count_python_s_w_2d81b7271db2c4c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d81b7271db2c4c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d81b7271db2c4c8)]
    fn native_2d81b7271db2c4c8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d81b7271db2c4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d81b7271db2c4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D81B7271DB2C4C8, GROUP_NAME, "count_rust_s_w_2d81b7271db2c4c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d81b7271db2c4c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d81b7271db2c4c8)]
    fn rust_2d81b7271db2c4c8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d81b7271db2c4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d81b7271db2c4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D81B7271DB2C4C8,
        GROUP_NAME,
        "count_rust_s_w_2d81b7271db2c4c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d81b7271db2c4c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d81b7271db2c4c8)]
    fn reference_2d81b7271db2c4c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d81b7271db2c4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6be3f434a52a5c3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BE3F434A52A5C3F,
        GROUP_NAME,
        "count_python_p_name_ffn_p_6be3f434a52a5c3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6be3f434a52a5c3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6be3f434a52a5c3f)]
    fn native_6be3f434a52a5c3f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6be3f434a52a5c3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6be3f434a52a5c3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BE3F434A52A5C3F,
        GROUP_NAME,
        "count_rust_p_name_ffn_p_6be3f434a52a5c3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6be3f434a52a5c3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6be3f434a52a5c3f)]
    fn rust_6be3f434a52a5c3f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6be3f434a52a5c3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6be3f434a52a5c3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BE3F434A52A5C3F,
        GROUP_NAME,
        "count_rust_p_name_ffn_p_6be3f434a52a5c3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6be3f434a52a5c3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6be3f434a52a5c3f)]
    fn reference_6be3f434a52a5c3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6be3f434a52a5c3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a14c89f2ffcec009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A14C89F2FFCEC009,
        GROUP_NAME,
        "count_python_c1_0_9_s_a14c89f2ffcec009"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::space_run(args = (8usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::alternating(args = (10usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a14c89f2ffcec009)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a14c89f2ffcec009)]
    fn native_a14c89f2ffcec009(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a14c89f2ffcec009"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a14c89f2ffcec009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A14C89F2FFCEC009,
        GROUP_NAME,
        "count_rust_c1_0_9_s_a14c89f2ffcec009"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a14c89f2ffcec009)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a14c89f2ffcec009)]
    fn rust_a14c89f2ffcec009(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a14c89f2ffcec009"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a14c89f2ffcec009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A14C89F2FFCEC009,
        GROUP_NAME,
        "count_rust_c1_0_9_s_a14c89f2ffcec009"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a14c89f2ffcec009)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a14c89f2ffcec009)]
    fn reference_a14c89f2ffcec009(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a14c89f2ffcec009"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b750679aeed950c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B750679AEED950C,
        GROUP_NAME,
        "count_python_cfgy_8b750679aeed950c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b750679aeed950c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b750679aeed950c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b750679aeed950c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b750679aeed950c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b750679aeed950c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b750679aeed950c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b750679aeed950c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b750679aeed950c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b750679aeed950c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b750679aeed950c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b750679aeed950c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b750679aeed950c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b750679aeed950c)]
    fn native_8b750679aeed950c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b750679aeed950c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b750679aeed950c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8B750679AEED950C, GROUP_NAME, "count_rust_cfgy_8b750679aeed950c")]
    #[bench::empty(args = (0usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b750679aeed950c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b750679aeed950c)]
    fn rust_8b750679aeed950c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b750679aeed950c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b750679aeed950c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B750679AEED950C,
        GROUP_NAME,
        "count_rust_cfgy_8b750679aeed950c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b750679aeed950c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b750679aeed950c)]
    fn reference_8b750679aeed950c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b750679aeed950c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_235c0323243c5fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_235C0323243C5FEE,
        GROUP_NAME,
        "count_python_w_release_version_235c0323243c5fee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_235c0323243c5fee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_235c0323243c5fee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_235c0323243c5fee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_235c0323243c5fee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_235c0323243c5fee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_235c0323243c5fee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_235c0323243c5fee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_235c0323243c5fee)]
    #[bench::space_run(args = (8usize), setup = setup_native_235c0323243c5fee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_235c0323243c5fee)]
    #[bench::alternating(args = (10usize), setup = setup_native_235c0323243c5fee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_235c0323243c5fee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_235c0323243c5fee)]
    fn native_235c0323243c5fee(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_235c0323243c5fee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_235c0323243c5fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_235C0323243C5FEE,
        GROUP_NAME,
        "count_rust_w_release_version_235c0323243c5fee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_235c0323243c5fee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_235c0323243c5fee)]
    fn rust_235c0323243c5fee(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_235c0323243c5fee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_235c0323243c5fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_235C0323243C5FEE,
        GROUP_NAME,
        "count_rust_w_release_version_235c0323243c5fee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_235c0323243c5fee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_235c0323243c5fee)]
    fn reference_235c0323243c5fee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_235c0323243c5fee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa536860c5f1dd9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AA536860C5F1DD9B, GROUP_NAME, "count_python_s_aa536860c5f1dd9b")]
    #[bench::empty(args = (0usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa536860c5f1dd9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa536860c5f1dd9b)]
    fn native_aa536860c5f1dd9b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa536860c5f1dd9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa536860c5f1dd9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA536860C5F1DD9B, GROUP_NAME, "count_rust_s_aa536860c5f1dd9b")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa536860c5f1dd9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa536860c5f1dd9b)]
    fn rust_aa536860c5f1dd9b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa536860c5f1dd9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa536860c5f1dd9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA536860C5F1DD9B,
        GROUP_NAME,
        "count_rust_s_aa536860c5f1dd9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa536860c5f1dd9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa536860c5f1dd9b)]
    fn reference_aa536860c5f1dd9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa536860c5f1dd9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ac4be549420a98a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AC4BE549420A98A,
        GROUP_NAME,
        "count_python_i_readme_changelog_license_0ac4be549420a98a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ac4be549420a98a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ac4be549420a98a)]
    fn native_0ac4be549420a98a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ac4be549420a98a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ac4be549420a98a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AC4BE549420A98A,
        GROUP_NAME,
        "count_rust_i_readme_changelog_license_0ac4be549420a98a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ac4be549420a98a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ac4be549420a98a)]
    fn rust_0ac4be549420a98a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ac4be549420a98a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ac4be549420a98a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AC4BE549420A98A,
        GROUP_NAME,
        "count_rust_i_readme_changelog_license_0ac4be549420a98a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ac4be549420a98a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ac4be549420a98a)]
    fn reference_0ac4be549420a98a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ac4be549420a98a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_260a0c8fdf88ddc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_260A0C8FDF88DDC1,
        GROUP_NAME,
        "count_rust_a_za_z_260a0c8fdf88ddc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_260a0c8fdf88ddc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_260a0c8fdf88ddc1)]
    fn rust_260a0c8fdf88ddc1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_260a0c8fdf88ddc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_260a0c8fdf88ddc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_260A0C8FDF88DDC1,
        GROUP_NAME,
        "count_rust_a_za_z_260a0c8fdf88ddc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_260a0c8fdf88ddc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_260a0c8fdf88ddc1)]
    fn reference_260a0c8fdf88ddc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_260a0c8fdf88ddc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38cf0ef2a3d34646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38CF0EF2A3D34646,
        GROUP_NAME,
        "count_python_w_bb_rr_38cf0ef2a3d34646"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::space_run(args = (8usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::alternating(args = (10usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38cf0ef2a3d34646)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38cf0ef2a3d34646)]
    fn native_38cf0ef2a3d34646(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38cf0ef2a3d34646"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38cf0ef2a3d34646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38CF0EF2A3D34646,
        GROUP_NAME,
        "count_rust_w_bb_rr_38cf0ef2a3d34646"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38cf0ef2a3d34646)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38cf0ef2a3d34646)]
    fn rust_38cf0ef2a3d34646(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38cf0ef2a3d34646"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38cf0ef2a3d34646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38CF0EF2A3D34646,
        GROUP_NAME,
        "count_rust_w_bb_rr_38cf0ef2a3d34646"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38cf0ef2a3d34646)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38cf0ef2a3d34646)]
    fn reference_38cf0ef2a3d34646(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38cf0ef2a3d34646"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9aa8398329dc2f44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AA8398329DC2F44,
        GROUP_NAME,
        "count_python_w_uu_rr_9aa8398329dc2f44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::space_run(args = (8usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::alternating(args = (10usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9aa8398329dc2f44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9aa8398329dc2f44)]
    fn native_9aa8398329dc2f44(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9aa8398329dc2f44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9aa8398329dc2f44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AA8398329DC2F44,
        GROUP_NAME,
        "count_rust_w_uu_rr_9aa8398329dc2f44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9aa8398329dc2f44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9aa8398329dc2f44)]
    fn rust_9aa8398329dc2f44(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9aa8398329dc2f44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9aa8398329dc2f44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AA8398329DC2F44,
        GROUP_NAME,
        "count_rust_w_uu_rr_9aa8398329dc2f44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9aa8398329dc2f44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9aa8398329dc2f44)]
    fn reference_9aa8398329dc2f44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9aa8398329dc2f44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a53b932ec4f1d416(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A53B932EC4F1D416,
        GROUP_NAME,
        "count_python_n_a_s_subroutine_a53b932ec4f1d416"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::space_run(args = (8usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::alternating(args = (10usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a53b932ec4f1d416)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a53b932ec4f1d416)]
    fn native_a53b932ec4f1d416(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a53b932ec4f1d416"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a53b932ec4f1d416(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A53B932EC4F1D416,
        GROUP_NAME,
        "count_rust_n_a_s_subroutine_a53b932ec4f1d416"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a53b932ec4f1d416)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a53b932ec4f1d416)]
    fn rust_a53b932ec4f1d416(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a53b932ec4f1d416"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a53b932ec4f1d416(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A53B932EC4F1D416,
        GROUP_NAME,
        "count_rust_n_a_s_subroutine_a53b932ec4f1d416"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a53b932ec4f1d416)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a53b932ec4f1d416)]
    fn reference_a53b932ec4f1d416(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a53b932ec4f1d416"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7b7ad8fa0ebe64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7B7AD8FA0EBE64F,
        GROUP_NAME,
        "count_python_n_a_s_include_f7b7ad8fa0ebe64f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7b7ad8fa0ebe64f)]
    fn native_f7b7ad8fa0ebe64f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7b7ad8fa0ebe64f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7b7ad8fa0ebe64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7B7AD8FA0EBE64F,
        GROUP_NAME,
        "count_rust_n_a_s_include_f7b7ad8fa0ebe64f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7b7ad8fa0ebe64f)]
    fn rust_f7b7ad8fa0ebe64f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7b7ad8fa0ebe64f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7b7ad8fa0ebe64f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7B7AD8FA0EBE64F,
        GROUP_NAME,
        "count_rust_n_a_s_include_f7b7ad8fa0ebe64f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7b7ad8fa0ebe64f)]
    fn reference_f7b7ad8fa0ebe64f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7b7ad8fa0ebe64f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1786775cb7ef25c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1786775CB7EF25C3,
        GROUP_NAME,
        "count_python_n_a_include_s_1786775cb7ef25c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1786775cb7ef25c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1786775cb7ef25c3)]
    fn native_1786775cb7ef25c3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1786775cb7ef25c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1786775cb7ef25c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1786775CB7EF25C3,
        GROUP_NAME,
        "count_rust_n_a_include_s_1786775cb7ef25c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1786775cb7ef25c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1786775cb7ef25c3)]
    fn rust_1786775cb7ef25c3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1786775cb7ef25c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1786775cb7ef25c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1786775CB7EF25C3,
        GROUP_NAME,
        "count_rust_n_a_include_s_1786775cb7ef25c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1786775cb7ef25c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1786775cb7ef25c3)]
    fn reference_1786775cb7ef25c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1786775cb7ef25c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef0dafc0c1ee8e53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF0DAFC0C1EE8E53,
        GROUP_NAME,
        "count_python_p_namever_p_name_ef0dafc0c1ee8e53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef0dafc0c1ee8e53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef0dafc0c1ee8e53)]
    fn native_ef0dafc0c1ee8e53(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef0dafc0c1ee8e53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef0dafc0c1ee8e53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF0DAFC0C1EE8E53,
        GROUP_NAME,
        "count_rust_p_namever_p_name_ef0dafc0c1ee8e53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef0dafc0c1ee8e53)]
    fn rust_ef0dafc0c1ee8e53(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef0dafc0c1ee8e53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef0dafc0c1ee8e53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF0DAFC0C1EE8E53,
        GROUP_NAME,
        "count_rust_p_namever_p_name_ef0dafc0c1ee8e53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef0dafc0c1ee8e53)]
    fn reference_ef0dafc0c1ee8e53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef0dafc0c1ee8e53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2726fb9d7435c47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2726FB9D7435C47,
        GROUP_NAME,
        "count_python_a_za_z0_9_a2726fb9d7435c47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2726fb9d7435c47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2726fb9d7435c47)]
    fn native_a2726fb9d7435c47(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2726fb9d7435c47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2726fb9d7435c47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2726FB9D7435C47,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a2726fb9d7435c47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2726fb9d7435c47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2726fb9d7435c47)]
    fn rust_a2726fb9d7435c47(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2726fb9d7435c47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2726fb9d7435c47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2726FB9D7435C47,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a2726fb9d7435c47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2726fb9d7435c47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2726fb9d7435c47)]
    fn reference_a2726fb9d7435c47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2726fb9d7435c47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbd7e5f67b3325eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBD7E5F67B3325EB,
        GROUP_NAME,
        "count_python_c_1_9_1_bbd7e5f67b3325eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbd7e5f67b3325eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbd7e5f67b3325eb)]
    fn native_bbd7e5f67b3325eb(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbd7e5f67b3325eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbd7e5f67b3325eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBD7E5F67B3325EB,
        GROUP_NAME,
        "count_rust_c_1_9_1_bbd7e5f67b3325eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbd7e5f67b3325eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbd7e5f67b3325eb)]
    fn rust_bbd7e5f67b3325eb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbd7e5f67b3325eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbd7e5f67b3325eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBD7E5F67B3325EB,
        GROUP_NAME,
        "count_rust_c_1_9_1_bbd7e5f67b3325eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbd7e5f67b3325eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbd7e5f67b3325eb)]
    fn reference_bbd7e5f67b3325eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbd7e5f67b3325eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_985061ca0f952105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_985061CA0F952105,
        GROUP_NAME,
        "count_python_s_1_9_1_985061ca0f952105"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_985061ca0f952105)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_985061ca0f952105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_985061ca0f952105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_985061ca0f952105)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_985061ca0f952105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_985061ca0f952105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_985061ca0f952105)]
    #[bench::zero_run(args = (7usize), setup = setup_native_985061ca0f952105)]
    #[bench::space_run(args = (8usize), setup = setup_native_985061ca0f952105)]
    #[bench::newline_run(args = (9usize), setup = setup_native_985061ca0f952105)]
    #[bench::alternating(args = (10usize), setup = setup_native_985061ca0f952105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_985061ca0f952105)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_985061ca0f952105)]
    fn native_985061ca0f952105(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_985061ca0f952105"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_985061ca0f952105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_985061CA0F952105,
        GROUP_NAME,
        "count_rust_s_1_9_1_985061ca0f952105"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_985061ca0f952105)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_985061ca0f952105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_985061ca0f952105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_985061ca0f952105)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_985061ca0f952105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_985061ca0f952105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_985061ca0f952105)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_985061ca0f952105)]
    #[bench::space_run(args = (8usize), setup = setup_rust_985061ca0f952105)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_985061ca0f952105)]
    #[bench::alternating(args = (10usize), setup = setup_rust_985061ca0f952105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_985061ca0f952105)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_985061ca0f952105)]
    fn rust_985061ca0f952105(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_985061ca0f952105"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_985061ca0f952105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_985061CA0F952105,
        GROUP_NAME,
        "count_rust_s_1_9_1_985061ca0f952105"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_985061ca0f952105)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_985061ca0f952105)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_985061ca0f952105)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_985061ca0f952105)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_985061ca0f952105)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_985061ca0f952105)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_985061ca0f952105)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_985061ca0f952105)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_985061ca0f952105)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_985061ca0f952105)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_985061ca0f952105)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_985061ca0f952105)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_985061ca0f952105)]
    fn reference_985061ca0f952105(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_985061ca0f952105"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21f68daeb9e56741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21F68DAEB9E56741,
        GROUP_NAME,
        "count_python_s_s_s_21f68daeb9e56741"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::space_run(args = (8usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::alternating(args = (10usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21f68daeb9e56741)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21f68daeb9e56741)]
    fn native_21f68daeb9e56741(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21f68daeb9e56741"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21f68daeb9e56741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_21F68DAEB9E56741, GROUP_NAME, "count_rust_s_s_s_21f68daeb9e56741")]
    #[bench::empty(args = (0usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21f68daeb9e56741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21f68daeb9e56741)]
    fn rust_21f68daeb9e56741(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21f68daeb9e56741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21f68daeb9e56741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21F68DAEB9E56741,
        GROUP_NAME,
        "count_rust_s_s_s_21f68daeb9e56741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21f68daeb9e56741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21f68daeb9e56741)]
    fn reference_21f68daeb9e56741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21f68daeb9e56741"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8404633995542a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8404633995542A25,
        GROUP_NAME,
        "count_python_pattern_8404633995542a25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8404633995542a25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8404633995542a25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8404633995542a25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8404633995542a25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8404633995542a25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8404633995542a25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8404633995542a25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8404633995542a25)]
    #[bench::space_run(args = (8usize), setup = setup_native_8404633995542a25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8404633995542a25)]
    #[bench::alternating(args = (10usize), setup = setup_native_8404633995542a25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8404633995542a25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8404633995542a25)]
    fn native_8404633995542a25(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8404633995542a25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8404633995542a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8404633995542A25,
        GROUP_NAME,
        "count_rust_pattern_8404633995542a25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8404633995542a25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8404633995542a25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8404633995542a25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8404633995542a25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8404633995542a25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8404633995542a25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8404633995542a25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8404633995542a25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8404633995542a25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8404633995542a25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8404633995542a25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8404633995542a25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8404633995542a25)]
    fn rust_8404633995542a25(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8404633995542a25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8404633995542a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8404633995542A25,
        GROUP_NAME,
        "count_rust_pattern_8404633995542a25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8404633995542a25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8404633995542a25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8404633995542a25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8404633995542a25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8404633995542a25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8404633995542a25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8404633995542a25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8404633995542a25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8404633995542a25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8404633995542a25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8404633995542a25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8404633995542a25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8404633995542a25)]
    fn reference_8404633995542a25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8404633995542a25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_997256a45eb2d445(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_997256A45EB2D445,
        GROUP_NAME,
        "count_python_pattern_997256a45eb2d445"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_997256a45eb2d445)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_997256a45eb2d445)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_997256a45eb2d445)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_997256a45eb2d445)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_997256a45eb2d445)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_997256a45eb2d445)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_997256a45eb2d445)]
    #[bench::zero_run(args = (7usize), setup = setup_native_997256a45eb2d445)]
    #[bench::space_run(args = (8usize), setup = setup_native_997256a45eb2d445)]
    #[bench::newline_run(args = (9usize), setup = setup_native_997256a45eb2d445)]
    #[bench::alternating(args = (10usize), setup = setup_native_997256a45eb2d445)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_997256a45eb2d445)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_997256a45eb2d445)]
    fn native_997256a45eb2d445(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_997256a45eb2d445"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_997256a45eb2d445(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_997256A45EB2D445,
        GROUP_NAME,
        "count_rust_pattern_997256a45eb2d445"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::space_run(args = (8usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::alternating(args = (10usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_997256a45eb2d445)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_997256a45eb2d445)]
    fn rust_997256a45eb2d445(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_997256a45eb2d445"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_997256a45eb2d445(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_997256A45EB2D445,
        GROUP_NAME,
        "count_rust_pattern_997256a45eb2d445"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_997256a45eb2d445)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_997256a45eb2d445)]
    fn reference_997256a45eb2d445(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_997256a45eb2d445"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da0b4f08b2853f4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA0B4F08B2853F4D,
        GROUP_NAME,
        "count_python_mts_e_l_aeo_da0b4f08b2853f4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da0b4f08b2853f4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da0b4f08b2853f4d)]
    fn native_da0b4f08b2853f4d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da0b4f08b2853f4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da0b4f08b2853f4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA0B4F08B2853F4D,
        GROUP_NAME,
        "count_rust_mts_e_l_aeo_da0b4f08b2853f4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da0b4f08b2853f4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da0b4f08b2853f4d)]
    fn rust_da0b4f08b2853f4d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da0b4f08b2853f4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da0b4f08b2853f4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA0B4F08B2853F4D,
        GROUP_NAME,
        "count_rust_mts_e_l_aeo_da0b4f08b2853f4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da0b4f08b2853f4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da0b4f08b2853f4d)]
    fn reference_da0b4f08b2853f4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da0b4f08b2853f4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6790ab676de00c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6790AB676DE00C5,
        GROUP_NAME,
        "count_python_s_s_f6790ab676de00c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6790ab676de00c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6790ab676de00c5)]
    fn native_f6790ab676de00c5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6790ab676de00c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6790ab676de00c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F6790AB676DE00C5, GROUP_NAME, "count_rust_s_s_f6790ab676de00c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6790ab676de00c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6790ab676de00c5)]
    fn rust_f6790ab676de00c5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6790ab676de00c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6790ab676de00c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6790AB676DE00C5,
        GROUP_NAME,
        "count_rust_s_s_f6790ab676de00c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6790ab676de00c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6790ab676de00c5)]
    fn reference_f6790ab676de00c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6790ab676de00c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a6af848fd734b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7A6AF848FD734B44, GROUP_NAME, "count_python_s_7a6af848fd734b44")]
    #[bench::empty(args = (0usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a6af848fd734b44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a6af848fd734b44)]
    fn native_7a6af848fd734b44(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a6af848fd734b44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a6af848fd734b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7A6AF848FD734B44, GROUP_NAME, "count_rust_s_7a6af848fd734b44")]
    #[bench::empty(args = (0usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a6af848fd734b44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a6af848fd734b44)]
    fn rust_7a6af848fd734b44(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a6af848fd734b44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a6af848fd734b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A6AF848FD734B44,
        GROUP_NAME,
        "count_rust_s_7a6af848fd734b44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a6af848fd734b44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a6af848fd734b44)]
    fn reference_7a6af848fd734b44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a6af848fd734b44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c00c9f4cce14d4fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C00C9F4CCE14D4FA,
        GROUP_NAME,
        "count_python_2_3_in_not_c00c9f4cce14d4fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c00c9f4cce14d4fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c00c9f4cce14d4fa)]
    fn native_c00c9f4cce14d4fa(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c00c9f4cce14d4fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c00c9f4cce14d4fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C00C9F4CCE14D4FA,
        GROUP_NAME,
        "count_rust_2_3_in_not_c00c9f4cce14d4fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c00c9f4cce14d4fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c00c9f4cce14d4fa)]
    fn rust_c00c9f4cce14d4fa(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c00c9f4cce14d4fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c00c9f4cce14d4fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C00C9F4CCE14D4FA,
        GROUP_NAME,
        "count_rust_2_3_in_not_c00c9f4cce14d4fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c00c9f4cce14d4fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c00c9f4cce14d4fa)]
    fn reference_c00c9f4cce14d4fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c00c9f4cce14d4fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_694d0641bc5e8774(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_694D0641BC5E8774,
        GROUP_NAME,
        "count_python_p_coeff_d_d_694d0641bc5e8774"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::zero_run(args = (7usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::space_run(args = (8usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::newline_run(args = (9usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::alternating(args = (10usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_694d0641bc5e8774)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_694d0641bc5e8774)]
    fn native_694d0641bc5e8774(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_694d0641bc5e8774"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_694d0641bc5e8774(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_694D0641BC5E8774,
        GROUP_NAME,
        "count_rust_p_coeff_d_d_694d0641bc5e8774"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::space_run(args = (8usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::alternating(args = (10usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_694d0641bc5e8774)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_694d0641bc5e8774)]
    fn rust_694d0641bc5e8774(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_694d0641bc5e8774"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_694d0641bc5e8774(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_694D0641BC5E8774,
        GROUP_NAME,
        "count_rust_p_coeff_d_d_694d0641bc5e8774"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_694d0641bc5e8774)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_694d0641bc5e8774)]
    fn reference_694d0641bc5e8774(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_694d0641bc5e8774"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b561941b549bc6dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B561941B549BC6DC,
        GROUP_NAME,
        "count_python_s_d_2_d_b561941b549bc6dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b561941b549bc6dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b561941b549bc6dc)]
    fn native_b561941b549bc6dc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b561941b549bc6dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b561941b549bc6dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B561941B549BC6DC,
        GROUP_NAME,
        "count_rust_s_d_2_d_b561941b549bc6dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b561941b549bc6dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b561941b549bc6dc)]
    fn rust_b561941b549bc6dc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b561941b549bc6dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b561941b549bc6dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B561941B549BC6DC,
        GROUP_NAME,
        "count_rust_s_d_2_d_b561941b549bc6dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b561941b549bc6dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b561941b549bc6dc)]
    fn reference_b561941b549bc6dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b561941b549bc6dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_986e07e7d980b800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_986E07E7D980B800,
        GROUP_NAME,
        "count_python_a_za_z0_9_986e07e7d980b800"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_986e07e7d980b800)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_986e07e7d980b800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_986e07e7d980b800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_986e07e7d980b800)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_986e07e7d980b800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_986e07e7d980b800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_986e07e7d980b800)]
    #[bench::zero_run(args = (7usize), setup = setup_native_986e07e7d980b800)]
    #[bench::space_run(args = (8usize), setup = setup_native_986e07e7d980b800)]
    #[bench::newline_run(args = (9usize), setup = setup_native_986e07e7d980b800)]
    #[bench::alternating(args = (10usize), setup = setup_native_986e07e7d980b800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_986e07e7d980b800)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_986e07e7d980b800)]
    fn native_986e07e7d980b800(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_986e07e7d980b800"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_986e07e7d980b800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_986E07E7D980B800,
        GROUP_NAME,
        "count_rust_a_za_z0_9_986e07e7d980b800"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::space_run(args = (8usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::alternating(args = (10usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_986e07e7d980b800)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_986e07e7d980b800)]
    fn rust_986e07e7d980b800(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_986e07e7d980b800"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_986e07e7d980b800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_986E07E7D980B800,
        GROUP_NAME,
        "count_rust_a_za_z0_9_986e07e7d980b800"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_986e07e7d980b800)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_986e07e7d980b800)]
    fn reference_986e07e7d980b800(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_986e07e7d980b800"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39b7ef6d0028fb4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39B7EF6D0028FB4E,
        GROUP_NAME,
        "count_python_s_s_39b7ef6d0028fb4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39b7ef6d0028fb4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39b7ef6d0028fb4e)]
    fn native_39b7ef6d0028fb4e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39b7ef6d0028fb4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39b7ef6d0028fb4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_39B7EF6D0028FB4E, GROUP_NAME, "count_rust_s_s_39b7ef6d0028fb4e")]
    #[bench::empty(args = (0usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39b7ef6d0028fb4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39b7ef6d0028fb4e)]
    fn rust_39b7ef6d0028fb4e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39b7ef6d0028fb4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39b7ef6d0028fb4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39B7EF6D0028FB4E,
        GROUP_NAME,
        "count_rust_s_s_39b7ef6d0028fb4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39b7ef6d0028fb4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39b7ef6d0028fb4e)]
    fn reference_39b7ef6d0028fb4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39b7ef6d0028fb4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e01dc8416c376b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E01DC8416C376B15,
        GROUP_NAME,
        "count_python_2_3_s_e01dc8416c376b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::space_run(args = (8usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::alternating(args = (10usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e01dc8416c376b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e01dc8416c376b15)]
    fn native_e01dc8416c376b15(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e01dc8416c376b15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e01dc8416c376b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E01DC8416C376B15, GROUP_NAME, "count_rust_2_3_s_e01dc8416c376b15")]
    #[bench::empty(args = (0usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e01dc8416c376b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e01dc8416c376b15)]
    fn rust_e01dc8416c376b15(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e01dc8416c376b15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e01dc8416c376b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E01DC8416C376B15,
        GROUP_NAME,
        "count_rust_2_3_s_e01dc8416c376b15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e01dc8416c376b15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e01dc8416c376b15)]
    fn reference_e01dc8416c376b15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e01dc8416c376b15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_896a32ae6423dfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_896A32AE6423DFBD,
        GROUP_NAME,
        "count_python_a_za_z0_9_896a32ae6423dfbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_896a32ae6423dfbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_896a32ae6423dfbd)]
    fn native_896a32ae6423dfbd(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_896a32ae6423dfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_896a32ae6423dfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_896A32AE6423DFBD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_896a32ae6423dfbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_896a32ae6423dfbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_896a32ae6423dfbd)]
    fn rust_896a32ae6423dfbd(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_896a32ae6423dfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_896a32ae6423dfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_896A32AE6423DFBD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_896a32ae6423dfbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_896a32ae6423dfbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_896a32ae6423dfbd)]
    fn reference_896a32ae6423dfbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_896a32ae6423dfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3744f29ab0e0dcbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3744F29AB0E0DCBF,
        GROUP_NAME,
        "count_python_4_t_s_p_3744f29ab0e0dcbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3744f29ab0e0dcbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3744f29ab0e0dcbf)]
    fn native_3744f29ab0e0dcbf(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3744f29ab0e0dcbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3744f29ab0e0dcbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3744F29AB0E0DCBF,
        GROUP_NAME,
        "count_rust_4_t_s_p_3744f29ab0e0dcbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3744f29ab0e0dcbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3744f29ab0e0dcbf)]
    fn rust_3744f29ab0e0dcbf(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3744f29ab0e0dcbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3744f29ab0e0dcbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3744F29AB0E0DCBF,
        GROUP_NAME,
        "count_rust_4_t_s_p_3744f29ab0e0dcbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3744f29ab0e0dcbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3744f29ab0e0dcbf)]
    fn reference_3744f29ab0e0dcbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3744f29ab0e0dcbf"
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
                criterion::BenchmarkId::new(NATIVE_0F224CD6F09C4713.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f224cd6f09c4713(regime);
                    bencher.iter(|| native_0f224cd6f09c4713(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F224CD6F09C4713.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f224cd6f09c4713(regime);
                    bencher.iter(|| rust_0f224cd6f09c4713(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F224CD6F09C4713.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f224cd6f09c4713(regime);
                    bencher.iter(|| reference_0f224cd6f09c4713(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D81B7271DB2C4C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d81b7271db2c4c8(regime);
                    bencher.iter(|| native_2d81b7271db2c4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D81B7271DB2C4C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d81b7271db2c4c8(regime);
                    bencher.iter(|| rust_2d81b7271db2c4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D81B7271DB2C4C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d81b7271db2c4c8(regime);
                    bencher.iter(|| reference_2d81b7271db2c4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BE3F434A52A5C3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6be3f434a52a5c3f(regime);
                    bencher.iter(|| native_6be3f434a52a5c3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BE3F434A52A5C3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6be3f434a52a5c3f(regime);
                    bencher.iter(|| rust_6be3f434a52a5c3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BE3F434A52A5C3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6be3f434a52a5c3f(regime);
                    bencher.iter(|| reference_6be3f434a52a5c3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A14C89F2FFCEC009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a14c89f2ffcec009(regime);
                    bencher.iter(|| native_a14c89f2ffcec009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A14C89F2FFCEC009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a14c89f2ffcec009(regime);
                    bencher.iter(|| rust_a14c89f2ffcec009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A14C89F2FFCEC009.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a14c89f2ffcec009(regime);
                    bencher.iter(|| reference_a14c89f2ffcec009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B750679AEED950C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b750679aeed950c(regime);
                    bencher.iter(|| native_8b750679aeed950c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B750679AEED950C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b750679aeed950c(regime);
                    bencher.iter(|| rust_8b750679aeed950c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B750679AEED950C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b750679aeed950c(regime);
                    bencher.iter(|| reference_8b750679aeed950c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_235C0323243C5FEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_235c0323243c5fee(regime);
                    bencher.iter(|| native_235c0323243c5fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_235C0323243C5FEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_235c0323243c5fee(regime);
                    bencher.iter(|| rust_235c0323243c5fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_235C0323243C5FEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_235c0323243c5fee(regime);
                    bencher.iter(|| reference_235c0323243c5fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA536860C5F1DD9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa536860c5f1dd9b(regime);
                    bencher.iter(|| native_aa536860c5f1dd9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA536860C5F1DD9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa536860c5f1dd9b(regime);
                    bencher.iter(|| rust_aa536860c5f1dd9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA536860C5F1DD9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa536860c5f1dd9b(regime);
                    bencher.iter(|| reference_aa536860c5f1dd9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AC4BE549420A98A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ac4be549420a98a(regime);
                    bencher.iter(|| native_0ac4be549420a98a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AC4BE549420A98A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ac4be549420a98a(regime);
                    bencher.iter(|| rust_0ac4be549420a98a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AC4BE549420A98A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ac4be549420a98a(regime);
                    bencher.iter(|| reference_0ac4be549420a98a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_260A0C8FDF88DDC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_260a0c8fdf88ddc1(regime);
                    bencher.iter(|| rust_260a0c8fdf88ddc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_260A0C8FDF88DDC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_260a0c8fdf88ddc1(regime);
                    bencher.iter(|| reference_260a0c8fdf88ddc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38CF0EF2A3D34646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38cf0ef2a3d34646(regime);
                    bencher.iter(|| native_38cf0ef2a3d34646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38CF0EF2A3D34646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38cf0ef2a3d34646(regime);
                    bencher.iter(|| rust_38cf0ef2a3d34646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38CF0EF2A3D34646.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38cf0ef2a3d34646(regime);
                    bencher.iter(|| reference_38cf0ef2a3d34646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AA8398329DC2F44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9aa8398329dc2f44(regime);
                    bencher.iter(|| native_9aa8398329dc2f44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AA8398329DC2F44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9aa8398329dc2f44(regime);
                    bencher.iter(|| rust_9aa8398329dc2f44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AA8398329DC2F44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9aa8398329dc2f44(regime);
                    bencher.iter(|| reference_9aa8398329dc2f44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A53B932EC4F1D416.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a53b932ec4f1d416(regime);
                    bencher.iter(|| native_a53b932ec4f1d416(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A53B932EC4F1D416.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a53b932ec4f1d416(regime);
                    bencher.iter(|| rust_a53b932ec4f1d416(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A53B932EC4F1D416.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a53b932ec4f1d416(regime);
                    bencher.iter(|| reference_a53b932ec4f1d416(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7B7AD8FA0EBE64F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7b7ad8fa0ebe64f(regime);
                    bencher.iter(|| native_f7b7ad8fa0ebe64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7B7AD8FA0EBE64F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7b7ad8fa0ebe64f(regime);
                    bencher.iter(|| rust_f7b7ad8fa0ebe64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7B7AD8FA0EBE64F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7b7ad8fa0ebe64f(regime);
                    bencher.iter(|| reference_f7b7ad8fa0ebe64f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1786775CB7EF25C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1786775cb7ef25c3(regime);
                    bencher.iter(|| native_1786775cb7ef25c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1786775CB7EF25C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1786775cb7ef25c3(regime);
                    bencher.iter(|| rust_1786775cb7ef25c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1786775CB7EF25C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1786775cb7ef25c3(regime);
                    bencher.iter(|| reference_1786775cb7ef25c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF0DAFC0C1EE8E53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef0dafc0c1ee8e53(regime);
                    bencher.iter(|| native_ef0dafc0c1ee8e53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF0DAFC0C1EE8E53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef0dafc0c1ee8e53(regime);
                    bencher.iter(|| rust_ef0dafc0c1ee8e53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF0DAFC0C1EE8E53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef0dafc0c1ee8e53(regime);
                    bencher.iter(|| reference_ef0dafc0c1ee8e53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2726FB9D7435C47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2726fb9d7435c47(regime);
                    bencher.iter(|| native_a2726fb9d7435c47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2726FB9D7435C47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2726fb9d7435c47(regime);
                    bencher.iter(|| rust_a2726fb9d7435c47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2726FB9D7435C47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2726fb9d7435c47(regime);
                    bencher.iter(|| reference_a2726fb9d7435c47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBD7E5F67B3325EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbd7e5f67b3325eb(regime);
                    bencher.iter(|| native_bbd7e5f67b3325eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBD7E5F67B3325EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbd7e5f67b3325eb(regime);
                    bencher.iter(|| rust_bbd7e5f67b3325eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBD7E5F67B3325EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbd7e5f67b3325eb(regime);
                    bencher.iter(|| reference_bbd7e5f67b3325eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_985061CA0F952105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_985061ca0f952105(regime);
                    bencher.iter(|| native_985061ca0f952105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_985061CA0F952105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_985061ca0f952105(regime);
                    bencher.iter(|| rust_985061ca0f952105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_985061CA0F952105.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_985061ca0f952105(regime);
                    bencher.iter(|| reference_985061ca0f952105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21F68DAEB9E56741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21f68daeb9e56741(regime);
                    bencher.iter(|| native_21f68daeb9e56741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21F68DAEB9E56741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21f68daeb9e56741(regime);
                    bencher.iter(|| rust_21f68daeb9e56741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21F68DAEB9E56741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21f68daeb9e56741(regime);
                    bencher.iter(|| reference_21f68daeb9e56741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8404633995542A25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8404633995542a25(regime);
                    bencher.iter(|| native_8404633995542a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8404633995542A25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8404633995542a25(regime);
                    bencher.iter(|| rust_8404633995542a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8404633995542A25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8404633995542a25(regime);
                    bencher.iter(|| reference_8404633995542a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_997256A45EB2D445.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_997256a45eb2d445(regime);
                    bencher.iter(|| native_997256a45eb2d445(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_997256A45EB2D445.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_997256a45eb2d445(regime);
                    bencher.iter(|| rust_997256a45eb2d445(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_997256A45EB2D445.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_997256a45eb2d445(regime);
                    bencher.iter(|| reference_997256a45eb2d445(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA0B4F08B2853F4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da0b4f08b2853f4d(regime);
                    bencher.iter(|| native_da0b4f08b2853f4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA0B4F08B2853F4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da0b4f08b2853f4d(regime);
                    bencher.iter(|| rust_da0b4f08b2853f4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA0B4F08B2853F4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da0b4f08b2853f4d(regime);
                    bencher.iter(|| reference_da0b4f08b2853f4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6790AB676DE00C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6790ab676de00c5(regime);
                    bencher.iter(|| native_f6790ab676de00c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6790AB676DE00C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6790ab676de00c5(regime);
                    bencher.iter(|| rust_f6790ab676de00c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6790AB676DE00C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6790ab676de00c5(regime);
                    bencher.iter(|| reference_f6790ab676de00c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A6AF848FD734B44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a6af848fd734b44(regime);
                    bencher.iter(|| native_7a6af848fd734b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A6AF848FD734B44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a6af848fd734b44(regime);
                    bencher.iter(|| rust_7a6af848fd734b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A6AF848FD734B44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a6af848fd734b44(regime);
                    bencher.iter(|| reference_7a6af848fd734b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C00C9F4CCE14D4FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c00c9f4cce14d4fa(regime);
                    bencher.iter(|| native_c00c9f4cce14d4fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C00C9F4CCE14D4FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c00c9f4cce14d4fa(regime);
                    bencher.iter(|| rust_c00c9f4cce14d4fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C00C9F4CCE14D4FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c00c9f4cce14d4fa(regime);
                    bencher.iter(|| reference_c00c9f4cce14d4fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_694D0641BC5E8774.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_694d0641bc5e8774(regime);
                    bencher.iter(|| native_694d0641bc5e8774(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_694D0641BC5E8774.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_694d0641bc5e8774(regime);
                    bencher.iter(|| rust_694d0641bc5e8774(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_694D0641BC5E8774.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_694d0641bc5e8774(regime);
                    bencher.iter(|| reference_694d0641bc5e8774(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B561941B549BC6DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b561941b549bc6dc(regime);
                    bencher.iter(|| native_b561941b549bc6dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B561941B549BC6DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b561941b549bc6dc(regime);
                    bencher.iter(|| rust_b561941b549bc6dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B561941B549BC6DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b561941b549bc6dc(regime);
                    bencher.iter(|| reference_b561941b549bc6dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_986E07E7D980B800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_986e07e7d980b800(regime);
                    bencher.iter(|| native_986e07e7d980b800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_986E07E7D980B800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_986e07e7d980b800(regime);
                    bencher.iter(|| rust_986e07e7d980b800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_986E07E7D980B800.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_986e07e7d980b800(regime);
                    bencher.iter(|| reference_986e07e7d980b800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39B7EF6D0028FB4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39b7ef6d0028fb4e(regime);
                    bencher.iter(|| native_39b7ef6d0028fb4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39B7EF6D0028FB4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39b7ef6d0028fb4e(regime);
                    bencher.iter(|| rust_39b7ef6d0028fb4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39B7EF6D0028FB4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39b7ef6d0028fb4e(regime);
                    bencher.iter(|| reference_39b7ef6d0028fb4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E01DC8416C376B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e01dc8416c376b15(regime);
                    bencher.iter(|| native_e01dc8416c376b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E01DC8416C376B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e01dc8416c376b15(regime);
                    bencher.iter(|| rust_e01dc8416c376b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E01DC8416C376B15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e01dc8416c376b15(regime);
                    bencher.iter(|| reference_e01dc8416c376b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_896A32AE6423DFBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_896a32ae6423dfbd(regime);
                    bencher.iter(|| native_896a32ae6423dfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_896A32AE6423DFBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_896a32ae6423dfbd(regime);
                    bencher.iter(|| rust_896a32ae6423dfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_896A32AE6423DFBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_896a32ae6423dfbd(regime);
                    bencher.iter(|| reference_896a32ae6423dfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3744F29AB0E0DCBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3744f29ab0e0dcbf(regime);
                    bencher.iter(|| native_3744f29ab0e0dcbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3744F29AB0E0DCBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3744f29ab0e0dcbf(regime);
                    bencher.iter(|| rust_3744f29ab0e0dcbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3744F29AB0E0DCBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3744f29ab0e0dcbf(regime);
                    bencher.iter(|| reference_3744f29ab0e0dcbf(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0F224CD6F09C4713 , RUST_0F224CD6F09C4713 , REFERENCE_0F224CD6F09C4713 , NATIVE_2D81B7271DB2C4C8 , RUST_2D81B7271DB2C4C8 , REFERENCE_2D81B7271DB2C4C8 , NATIVE_6BE3F434A52A5C3F , RUST_6BE3F434A52A5C3F , REFERENCE_6BE3F434A52A5C3F , NATIVE_A14C89F2FFCEC009 , RUST_A14C89F2FFCEC009 , REFERENCE_A14C89F2FFCEC009 , NATIVE_8B750679AEED950C , RUST_8B750679AEED950C , REFERENCE_8B750679AEED950C , NATIVE_235C0323243C5FEE , RUST_235C0323243C5FEE , REFERENCE_235C0323243C5FEE , NATIVE_AA536860C5F1DD9B , RUST_AA536860C5F1DD9B , REFERENCE_AA536860C5F1DD9B , NATIVE_0AC4BE549420A98A , RUST_0AC4BE549420A98A , REFERENCE_0AC4BE549420A98A , RUST_260A0C8FDF88DDC1 , REFERENCE_260A0C8FDF88DDC1 , NATIVE_38CF0EF2A3D34646 , RUST_38CF0EF2A3D34646 , REFERENCE_38CF0EF2A3D34646 , NATIVE_9AA8398329DC2F44 , RUST_9AA8398329DC2F44 , REFERENCE_9AA8398329DC2F44 , NATIVE_A53B932EC4F1D416 , RUST_A53B932EC4F1D416 , REFERENCE_A53B932EC4F1D416 , NATIVE_F7B7AD8FA0EBE64F , RUST_F7B7AD8FA0EBE64F , REFERENCE_F7B7AD8FA0EBE64F , NATIVE_1786775CB7EF25C3 , RUST_1786775CB7EF25C3 , REFERENCE_1786775CB7EF25C3 , NATIVE_EF0DAFC0C1EE8E53 , RUST_EF0DAFC0C1EE8E53 , REFERENCE_EF0DAFC0C1EE8E53 , NATIVE_A2726FB9D7435C47 , RUST_A2726FB9D7435C47 , REFERENCE_A2726FB9D7435C47 , NATIVE_BBD7E5F67B3325EB , RUST_BBD7E5F67B3325EB , REFERENCE_BBD7E5F67B3325EB , NATIVE_985061CA0F952105 , RUST_985061CA0F952105 , REFERENCE_985061CA0F952105 , NATIVE_21F68DAEB9E56741 , RUST_21F68DAEB9E56741 , REFERENCE_21F68DAEB9E56741 , NATIVE_8404633995542A25 , RUST_8404633995542A25 , REFERENCE_8404633995542A25 , NATIVE_997256A45EB2D445 , RUST_997256A45EB2D445 , REFERENCE_997256A45EB2D445 , NATIVE_DA0B4F08B2853F4D , RUST_DA0B4F08B2853F4D , REFERENCE_DA0B4F08B2853F4D , NATIVE_F6790AB676DE00C5 , RUST_F6790AB676DE00C5 , REFERENCE_F6790AB676DE00C5 , NATIVE_7A6AF848FD734B44 , RUST_7A6AF848FD734B44 , REFERENCE_7A6AF848FD734B44 , NATIVE_C00C9F4CCE14D4FA , RUST_C00C9F4CCE14D4FA , REFERENCE_C00C9F4CCE14D4FA , NATIVE_694D0641BC5E8774 , RUST_694D0641BC5E8774 , REFERENCE_694D0641BC5E8774 , NATIVE_B561941B549BC6DC , RUST_B561941B549BC6DC , REFERENCE_B561941B549BC6DC , NATIVE_986E07E7D980B800 , RUST_986E07E7D980B800 , REFERENCE_986E07E7D980B800 , NATIVE_39B7EF6D0028FB4E , RUST_39B7EF6D0028FB4E , REFERENCE_39B7EF6D0028FB4E , NATIVE_E01DC8416C376B15 , RUST_E01DC8416C376B15 , REFERENCE_E01DC8416C376B15 , NATIVE_896A32AE6423DFBD , RUST_896A32AE6423DFBD , REFERENCE_896A32AE6423DFBD , NATIVE_3744F29AB0E0DCBF , RUST_3744F29AB0E0DCBF , REFERENCE_3744F29AB0E0DCBF] , } , } ,);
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
