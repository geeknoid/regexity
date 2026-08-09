//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_001";
regexity::regex!(Native0, "^(.+?)_(.+)$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(.+?)_(.+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^([^ \\|]+?)\\[(.+)\\]$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([^ \\|]+?)\\[(.+)\\]$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(.+?)\\[(.+)\\]$", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(.+?)\\[(.+)\\]$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^([A-Z]+)(\\d{6})([CP])(\\d{8})$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^([A-Z]+)(\\d{6})([CP])(\\d{8})$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?P<language>[a-zA-Z]+)(?P<separator>[^a-zA-Z])(?P<territory>.+)$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?P<language>[a-zA-Z]+)(?P<separator>[^a-zA-Z])(?P<territory>.+)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([0-9a-fA-F]+)\\s", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([0-9a-fA-F]+)\\s", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?P<prefix>[a-z]+)://(?P<suffix>.*)$",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?P<prefix>[a-z]+)://(?P<suffix>.*)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(.+)(\\[[^\\]]+\\])$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(.+)(\\[[^\\]]+\\])$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^([^\\W\\d_]+)(\\d+)$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^([^\\W\\d_]+)(\\d+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(\\d+)(.*)$", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(\\d+)(.*)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^([^\\s]+)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^([^\\s]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(\\s+)[-=]+\\s*$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(\\s+)[-=]+\\s*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^([^\\s]+)\\s+([\\d\\.]+)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^([^\\s]+)\\s+([\\d\\.]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^([\\w\\.*+-]+)\\s*", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^([\\w\\.*+-]+)\\s*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^([\\w\\.-]+)\\s*", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^([\\w\\.-]+)\\s*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(\\d+)\\.(\\d+)\\.\\d+", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(\\d+)\\.(\\d+)\\.\\d+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(.+)\n[-=^#*]{5,}$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(.+)\n[-=^#*]{5,}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(#{1,6}) (.+?)(\\s*\\{\\s*#.*\\s*\\})\\s*$",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(#{1,6}) (.+?)(\\s*\\{\\s*#.*\\s*\\})\\s*$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\S*?)([a-zA-Z%!].*)", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\S*?)([a-zA-Z%!].*)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(.*?)(\\d*)$", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(.*?)(\\d*)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^([fturbFTURB]*)(.*)$", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^([fturbFTURB]*)(.*)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(\\s*)(\\w*)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(\\s*)(\\w*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(\\s*)(.*)", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\s*)(.*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(\\s*)()(\\S+)(.*$)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(\\s*)()(\\S+)(.*$)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(?P<project>.*)$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(?P<project>.*)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(?P<bucket>.*)$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(?P<bucket>.*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(\\s*)[^ ]?", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(\\s*)[^ ]?", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(.*)\\(__\\[POSTCOMPILE_(\\S+?)\\]\\)(.*)$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(.*)\\(__\\[POSTCOMPILE_(\\S+?)\\]\\)(.*)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?P<package>.*)==(?P<version>.*)$",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(?P<package>.*)==(?P<version>.*)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?P<path>.*):[0-9]+:[0-9]+: (?P<config>.*) is scheduled for removal in (?P<version>[0-9.]+)$",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(?P<path>.*):[0-9]+:[0-9]+: (?P<config>.*) is scheduled for removal in (?P<version>[0-9.]+)$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(?P<path>.*):[0-9]+:[0-9]+: UPDATE (?P<package>.*) from (?P<old>[0-9.]+) to (?P<new>[0-9.]+) (?P<link>https://.*)$",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(?P<path>.*):[0-9]+:[0-9]+: UPDATE (?P<package>.*) from (?P<old>[0-9.]+) to (?P<new>[0-9.]+) (?P<link>https://.*)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(\\s*)\\.\\.\\s+autosummary::\\s*",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(\\s*)\\.\\.\\s+autosummary::\\s*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8950usize,
        id: "645a240f3c059cb5",
        pattern: "^(.+?)_(.+)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/base.py#L694",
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
        index: 9758usize,
        id: "3896094fcec30cf2",
        pattern: "^([^ \\|]+?)\\[(.+)\\]$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/orm/util.py#L2270",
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
        index: 8942usize,
        id: "6a573217e0b801bc",
        pattern: "^(.+?)\\[(.+)\\]$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/typing.py#L492",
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
        index: 15603usize,
        id: "26a6844dd2d97d25",
        pattern: "^([A-Z]+)(\\d{6})([CP])(\\d{8})$",
        engine: "Python re",
        url: "https://github.com/Anupamvi/tradedesk/blob/90d95955edc3f191e9654666795f0f7c9dbcec52/multi_strategy_backtest.py#L49",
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
        index: 9484usize,
        id: "bc3029bb9a27b0b2",
        pattern: "^(?P<language>[a-zA-Z]+)(?P<separator>[^a-zA-Z])(?P<territory>.+)$",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/core/management/commands/makemessages.py#L434",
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
        index: 15425usize,
        id: "04a07ba21b1ee474",
        pattern: "^([0-9a-fA-F]+)\\s",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L114",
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
        index: 9500usize,
        id: "32723a4f9c83089b",
        pattern: "^(?P<prefix>[a-z]+)://(?P<suffix>.*)$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/compat.py#L983",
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
        index: 8908usize,
        id: "2654aa682f8b7258",
        pattern: "^(.+)(\\[[^\\]]+\\])$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/req/constructors.py#L58",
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
        index: 9806usize,
        id: "41fa48eaf7b80aff",
        pattern: "^([^\\W\\d_]+)(\\d+)$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/printing/conventions.py#L11",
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
        index: 9954usize,
        id: "7eaf490f29d40920",
        pattern: "^(\\d+)(.*)$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/installation/chooser.py#L307",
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
        index: 15377usize,
        id: "215ab6f50b5db9de",
        pattern: "^([^\\s]+)",
        engine: "Python re",
        url: "https://github.com/Narayan201120/promptops/blob/3e0b002bfa22ec79e006cf943e4103abf69334e9/backend/.venv/Lib/site-packages/prompt_toolkit/document.py#L35",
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
        index: 10065usize,
        id: "e4b12fab38ed8ac6",
        pattern: "^(\\s+)[-=]+\\s*$",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_typing/_add_docstring.py#L41",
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
        index: 9813usize,
        id: "1b01220987b9bc82",
        pattern: "^([^\\s]+)\\s+([\\d\\.]+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/distro/_distro.py#L1237",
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
        index: 9748usize,
        id: "6a2b08d7dc4244b3",
        pattern: "^([\\w\\.*+-]+)\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L45",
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
        index: 9749usize,
        id: "7dfeed0022ee858a",
        pattern: "^([\\w\\.-]+)\\s*",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L44",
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
        index: 9972usize,
        id: "34d997788b181f96",
        pattern: "^(\\d+)\\.(\\d+)\\.\\d+",
        engine: "Python re",
        url: "https://github.com/tiangolo/typer/blob/407d924044759cf9687662cd9638e940664a70f9/typer/_completion_classes.py#L77",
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
        index: 15055usize,
        id: "e6f785f84a82ac31",
        pattern: "^(.+)\n[-=^#*]{5,}$",
        engine: "Python re",
        url: "https://github.com/kovidgoyal/kitty/blob/dc5289beecb0ab52a5a5be6d59c09de988e30f2d/docs/extract-rst-targets.py#L9",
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
        index: 8745usize,
        id: "33e0fc1532305cf7",
        pattern: "^(#{1,6}) (.+?)(\\s*\\{\\s*#.*\\s*\\})\\s*$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/docs.py#L61",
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
        index: 9914usize,
        id: "885431c8c0fcd105",
        pattern: "^(\\S*?)([a-zA-Z%!].*)",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/css.py#L386",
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
        index: 8884usize,
        id: "b8d0bc6aa05e9674",
        pattern: "^(.*?)(\\d*)$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyutils.py#L35",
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
        index: 9875usize,
        id: "b8bf5dbcf62f9379",
        pattern: "^([fturbFTURB]*)(.*)$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/black/strings.py#L15",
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
        index: 10040usize,
        id: "0889c08975ca2bc5",
        pattern: "^(\\s*)(\\w*)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/codecontext.py#L26",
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
        index: 10030usize,
        id: "6a9c00c090c74c54",
        pattern: "^(\\s*)(.*)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/splitinput.py#L62",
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
        index: 10029usize,
        id: "75cfabc204ef8620",
        pattern: "^(\\s*)()(\\S+)(.*$)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/alias.py#L38",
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
        index: 15173usize,
        id: "327bf6c8ca47fb98",
        pattern: "^(?P<project>.*)$",
        engine: "Python re",
        url: "https://github.com/taha-0007/projet-dev-mobile-a7san-7issa/blob/53754eedaae311cbdc93f4b74fefe806cdf92179/edu_backend/venv/Lib/site-packages/google/cloud/_storage_v2/services/storage/async_client.py#L706",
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
        index: 15172usize,
        id: "94082b63a7c77345",
        pattern: "^(?P<bucket>.*)$",
        engine: "Python re",
        url: "https://github.com/taha-0007/projet-dev-mobile-a7san-7issa/blob/53754eedaae311cbdc93f4b74fefe806cdf92179/edu_backend/venv/Lib/site-packages/google/cloud/_storage_v2/services/storage/async_client.py#L428",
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
        index: 10048usize,
        id: "a09033322922198a",
        pattern: "^(\\s*)[^ ]?",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L145",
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
        index: 8864usize,
        id: "279ff8c6216eb814",
        pattern: "^(.*)\\(__\\[POSTCOMPILE_(\\S+?)\\]\\)(.*)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L3925",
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
        index: 9495usize,
        id: "649d6d231f6d4179",
        pattern: "^(?P<package>.*)==(?P<version>.*)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/update-sanity-requirements.py#L99",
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
        index: 9498usize,
        id: "eb612a2b007e0a8a",
        pattern: "^(?P<path>.*):[0-9]+:[0-9]+: (?P<config>.*) is scheduled for removal in (?P<version>[0-9.]+)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/create-bulk-issues.py#L201",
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
        index: 9499usize,
        id: "d387f68a1820742c",
        pattern: "^(?P<path>.*):[0-9]+:[0-9]+: UPDATE (?P<package>.*) from (?P<old>[0-9.]+) to (?P<new>[0-9.]+) (?P<link>https://.*)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/create-bulk-issues.py#L234",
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
        index: 10051usize,
        id: "05c0ec2588d94b59",
        pattern: "^(\\s*)\\.\\.\\s+autosummary::\\s*",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/generate.py#L795",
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
    fn setup_native_645a240f3c059cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_645A240F3C059CB5,
        GROUP_NAME,
        "count_python_pattern_645a240f3c059cb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_645a240f3c059cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_645a240f3c059cb5)]
    fn native_645a240f3c059cb5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_645a240f3c059cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_645a240f3c059cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_645A240F3C059CB5,
        GROUP_NAME,
        "count_rust_pattern_645a240f3c059cb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_645a240f3c059cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_645a240f3c059cb5)]
    fn rust_645a240f3c059cb5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_645a240f3c059cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_645a240f3c059cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_645A240F3C059CB5,
        GROUP_NAME,
        "count_rust_pattern_645a240f3c059cb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_645a240f3c059cb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_645a240f3c059cb5)]
    fn reference_645a240f3c059cb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_645a240f3c059cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3896094fcec30cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3896094FCEC30CF2,
        GROUP_NAME,
        "count_python_pattern_3896094fcec30cf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::space_run(args = (8usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::alternating(args = (10usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3896094fcec30cf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3896094fcec30cf2)]
    fn native_3896094fcec30cf2(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3896094fcec30cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3896094fcec30cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3896094FCEC30CF2,
        GROUP_NAME,
        "count_rust_pattern_3896094fcec30cf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3896094fcec30cf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3896094fcec30cf2)]
    fn rust_3896094fcec30cf2(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3896094fcec30cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3896094fcec30cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3896094FCEC30CF2,
        GROUP_NAME,
        "count_rust_pattern_3896094fcec30cf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3896094fcec30cf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3896094fcec30cf2)]
    fn reference_3896094fcec30cf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3896094fcec30cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a573217e0b801bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A573217E0B801BC,
        GROUP_NAME,
        "count_python_pattern_6a573217e0b801bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a573217e0b801bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a573217e0b801bc)]
    fn native_6a573217e0b801bc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a573217e0b801bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a573217e0b801bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A573217E0B801BC,
        GROUP_NAME,
        "count_rust_pattern_6a573217e0b801bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a573217e0b801bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a573217e0b801bc)]
    fn rust_6a573217e0b801bc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a573217e0b801bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a573217e0b801bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A573217E0B801BC,
        GROUP_NAME,
        "count_rust_pattern_6a573217e0b801bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a573217e0b801bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a573217e0b801bc)]
    fn reference_6a573217e0b801bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a573217e0b801bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26a6844dd2d97d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26A6844DD2D97D25,
        GROUP_NAME,
        "count_python_a_z_d_6_26a6844dd2d97d25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::space_run(args = (8usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::alternating(args = (10usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26a6844dd2d97d25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26a6844dd2d97d25)]
    fn native_26a6844dd2d97d25(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26a6844dd2d97d25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26a6844dd2d97d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26A6844DD2D97D25,
        GROUP_NAME,
        "count_rust_a_z_d_6_26a6844dd2d97d25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26a6844dd2d97d25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26a6844dd2d97d25)]
    fn rust_26a6844dd2d97d25(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26a6844dd2d97d25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26a6844dd2d97d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26A6844DD2D97D25,
        GROUP_NAME,
        "count_rust_a_z_d_6_26a6844dd2d97d25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26a6844dd2d97d25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26a6844dd2d97d25)]
    fn reference_26a6844dd2d97d25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26a6844dd2d97d25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc3029bb9a27b0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC3029BB9A27B0B2,
        GROUP_NAME,
        "count_python_p_language_a_za_bc3029bb9a27b0b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc3029bb9a27b0b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc3029bb9a27b0b2)]
    fn native_bc3029bb9a27b0b2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc3029bb9a27b0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc3029bb9a27b0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC3029BB9A27B0B2,
        GROUP_NAME,
        "count_rust_p_language_a_za_bc3029bb9a27b0b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc3029bb9a27b0b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc3029bb9a27b0b2)]
    fn rust_bc3029bb9a27b0b2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc3029bb9a27b0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc3029bb9a27b0b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC3029BB9A27B0B2,
        GROUP_NAME,
        "count_rust_p_language_a_za_bc3029bb9a27b0b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc3029bb9a27b0b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc3029bb9a27b0b2)]
    fn reference_bc3029bb9a27b0b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc3029bb9a27b0b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04a07ba21b1ee474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04A07BA21B1EE474,
        GROUP_NAME,
        "count_python_0_9a_fa_f_04a07ba21b1ee474"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::space_run(args = (8usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::alternating(args = (10usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04a07ba21b1ee474)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04a07ba21b1ee474)]
    fn native_04a07ba21b1ee474(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04a07ba21b1ee474"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04a07ba21b1ee474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04A07BA21B1EE474,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_04a07ba21b1ee474"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04a07ba21b1ee474)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04a07ba21b1ee474)]
    fn rust_04a07ba21b1ee474(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04a07ba21b1ee474"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04a07ba21b1ee474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04A07BA21B1EE474,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_04a07ba21b1ee474"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04a07ba21b1ee474)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04a07ba21b1ee474)]
    fn reference_04a07ba21b1ee474(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04a07ba21b1ee474"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32723a4f9c83089b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32723A4F9C83089B,
        GROUP_NAME,
        "count_python_p_prefix_a_z_32723a4f9c83089b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::space_run(args = (8usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::alternating(args = (10usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32723a4f9c83089b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32723a4f9c83089b)]
    fn native_32723a4f9c83089b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32723a4f9c83089b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32723a4f9c83089b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32723A4F9C83089B,
        GROUP_NAME,
        "count_rust_p_prefix_a_z_32723a4f9c83089b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32723a4f9c83089b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32723a4f9c83089b)]
    fn rust_32723a4f9c83089b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32723a4f9c83089b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32723a4f9c83089b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32723A4F9C83089B,
        GROUP_NAME,
        "count_rust_p_prefix_a_z_32723a4f9c83089b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32723a4f9c83089b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32723a4f9c83089b)]
    fn reference_32723a4f9c83089b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32723a4f9c83089b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2654aa682f8b7258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2654AA682F8B7258,
        GROUP_NAME,
        "count_python_pattern_2654aa682f8b7258"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::space_run(args = (8usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::alternating(args = (10usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2654aa682f8b7258)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2654aa682f8b7258)]
    fn native_2654aa682f8b7258(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2654aa682f8b7258"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2654aa682f8b7258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2654AA682F8B7258,
        GROUP_NAME,
        "count_rust_pattern_2654aa682f8b7258"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2654aa682f8b7258)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2654aa682f8b7258)]
    fn rust_2654aa682f8b7258(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2654aa682f8b7258"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2654aa682f8b7258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2654AA682F8B7258,
        GROUP_NAME,
        "count_rust_pattern_2654aa682f8b7258"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2654aa682f8b7258)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2654aa682f8b7258)]
    fn reference_2654aa682f8b7258(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2654aa682f8b7258"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41fa48eaf7b80aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41FA48EAF7B80AFF,
        GROUP_NAME,
        "count_python_w_d_d_41fa48eaf7b80aff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::space_run(args = (8usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::alternating(args = (10usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41fa48eaf7b80aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41fa48eaf7b80aff)]
    fn native_41fa48eaf7b80aff(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41fa48eaf7b80aff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41fa48eaf7b80aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_41FA48EAF7B80AFF, GROUP_NAME, "count_rust_w_d_d_41fa48eaf7b80aff")]
    #[bench::empty(args = (0usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41fa48eaf7b80aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41fa48eaf7b80aff)]
    fn rust_41fa48eaf7b80aff(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41fa48eaf7b80aff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41fa48eaf7b80aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41FA48EAF7B80AFF,
        GROUP_NAME,
        "count_rust_w_d_d_41fa48eaf7b80aff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41fa48eaf7b80aff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41fa48eaf7b80aff)]
    fn reference_41fa48eaf7b80aff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41fa48eaf7b80aff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7eaf490f29d40920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7EAF490F29D40920, GROUP_NAME, "count_python_d_7eaf490f29d40920")]
    #[bench::empty(args = (0usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::space_run(args = (8usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::alternating(args = (10usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7eaf490f29d40920)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7eaf490f29d40920)]
    fn native_7eaf490f29d40920(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7eaf490f29d40920"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eaf490f29d40920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7EAF490F29D40920, GROUP_NAME, "count_rust_d_7eaf490f29d40920")]
    #[bench::empty(args = (0usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eaf490f29d40920)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eaf490f29d40920)]
    fn rust_7eaf490f29d40920(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eaf490f29d40920"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eaf490f29d40920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EAF490F29D40920,
        GROUP_NAME,
        "count_rust_d_7eaf490f29d40920"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eaf490f29d40920)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eaf490f29d40920)]
    fn reference_7eaf490f29d40920(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eaf490f29d40920"
        );
        std::hint::black_box(result)
    }
    fn setup_native_215ab6f50b5db9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_215AB6F50B5DB9DE, GROUP_NAME, "count_python_s_215ab6f50b5db9de")]
    #[bench::empty(args = (0usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::space_run(args = (8usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::alternating(args = (10usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_215ab6f50b5db9de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_215ab6f50b5db9de)]
    fn native_215ab6f50b5db9de(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_215ab6f50b5db9de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_215ab6f50b5db9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_215AB6F50B5DB9DE, GROUP_NAME, "count_rust_s_215ab6f50b5db9de")]
    #[bench::empty(args = (0usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_215ab6f50b5db9de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_215ab6f50b5db9de)]
    fn rust_215ab6f50b5db9de(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_215ab6f50b5db9de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_215ab6f50b5db9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_215AB6F50B5DB9DE,
        GROUP_NAME,
        "count_rust_s_215ab6f50b5db9de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_215ab6f50b5db9de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_215ab6f50b5db9de)]
    fn reference_215ab6f50b5db9de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_215ab6f50b5db9de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4b12fab38ed8ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4B12FAB38ED8AC6,
        GROUP_NAME,
        "count_python_s_s_e4b12fab38ed8ac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4b12fab38ed8ac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4b12fab38ed8ac6)]
    fn native_e4b12fab38ed8ac6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4b12fab38ed8ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4b12fab38ed8ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4B12FAB38ED8AC6, GROUP_NAME, "count_rust_s_s_e4b12fab38ed8ac6")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4b12fab38ed8ac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4b12fab38ed8ac6)]
    fn rust_e4b12fab38ed8ac6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4b12fab38ed8ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4b12fab38ed8ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4B12FAB38ED8AC6,
        GROUP_NAME,
        "count_rust_s_s_e4b12fab38ed8ac6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4b12fab38ed8ac6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4b12fab38ed8ac6)]
    fn reference_e4b12fab38ed8ac6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4b12fab38ed8ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b01220987b9bc82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B01220987B9BC82,
        GROUP_NAME,
        "count_python_s_s_d_1b01220987b9bc82"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b01220987b9bc82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b01220987b9bc82)]
    fn native_1b01220987b9bc82(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b01220987b9bc82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b01220987b9bc82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B01220987B9BC82, GROUP_NAME, "count_rust_s_s_d_1b01220987b9bc82")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b01220987b9bc82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b01220987b9bc82)]
    fn rust_1b01220987b9bc82(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b01220987b9bc82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b01220987b9bc82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B01220987B9BC82,
        GROUP_NAME,
        "count_rust_s_s_d_1b01220987b9bc82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b01220987b9bc82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b01220987b9bc82)]
    fn reference_1b01220987b9bc82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b01220987b9bc82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a2b08d7dc4244b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A2B08D7DC4244B3,
        GROUP_NAME,
        "count_python_w_s_6a2b08d7dc4244b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a2b08d7dc4244b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a2b08d7dc4244b3)]
    fn native_6a2b08d7dc4244b3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a2b08d7dc4244b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a2b08d7dc4244b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6A2B08D7DC4244B3, GROUP_NAME, "count_rust_w_s_6a2b08d7dc4244b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a2b08d7dc4244b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a2b08d7dc4244b3)]
    fn rust_6a2b08d7dc4244b3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a2b08d7dc4244b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a2b08d7dc4244b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A2B08D7DC4244B3,
        GROUP_NAME,
        "count_rust_w_s_6a2b08d7dc4244b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a2b08d7dc4244b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a2b08d7dc4244b3)]
    fn reference_6a2b08d7dc4244b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a2b08d7dc4244b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7dfeed0022ee858a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DFEED0022EE858A,
        GROUP_NAME,
        "count_python_w_s_7dfeed0022ee858a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7dfeed0022ee858a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7dfeed0022ee858a)]
    fn native_7dfeed0022ee858a(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7dfeed0022ee858a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dfeed0022ee858a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7DFEED0022EE858A, GROUP_NAME, "count_rust_w_s_7dfeed0022ee858a")]
    #[bench::empty(args = (0usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dfeed0022ee858a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dfeed0022ee858a)]
    fn rust_7dfeed0022ee858a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dfeed0022ee858a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dfeed0022ee858a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DFEED0022EE858A,
        GROUP_NAME,
        "count_rust_w_s_7dfeed0022ee858a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dfeed0022ee858a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dfeed0022ee858a)]
    fn reference_7dfeed0022ee858a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dfeed0022ee858a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34d997788b181f96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34D997788B181F96,
        GROUP_NAME,
        "count_python_d_d_d_34d997788b181f96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34d997788b181f96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34d997788b181f96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34d997788b181f96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34d997788b181f96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34d997788b181f96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34d997788b181f96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34d997788b181f96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34d997788b181f96)]
    #[bench::space_run(args = (8usize), setup = setup_native_34d997788b181f96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34d997788b181f96)]
    #[bench::alternating(args = (10usize), setup = setup_native_34d997788b181f96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34d997788b181f96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34d997788b181f96)]
    fn native_34d997788b181f96(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34d997788b181f96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34d997788b181f96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_34D997788B181F96, GROUP_NAME, "count_rust_d_d_d_34d997788b181f96")]
    #[bench::empty(args = (0usize), setup = setup_rust_34d997788b181f96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34d997788b181f96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34d997788b181f96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34d997788b181f96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34d997788b181f96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34d997788b181f96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34d997788b181f96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34d997788b181f96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34d997788b181f96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34d997788b181f96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34d997788b181f96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34d997788b181f96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34d997788b181f96)]
    fn rust_34d997788b181f96(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34d997788b181f96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34d997788b181f96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34D997788B181F96,
        GROUP_NAME,
        "count_rust_d_d_d_34d997788b181f96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34d997788b181f96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34d997788b181f96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34d997788b181f96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34d997788b181f96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34d997788b181f96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34d997788b181f96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34d997788b181f96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34d997788b181f96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34d997788b181f96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34d997788b181f96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34d997788b181f96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34d997788b181f96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34d997788b181f96)]
    fn reference_34d997788b181f96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34d997788b181f96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6f785f84a82ac31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E6F785F84A82AC31, GROUP_NAME, "count_python_5_e6f785f84a82ac31")]
    #[bench::empty(args = (0usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6f785f84a82ac31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6f785f84a82ac31)]
    fn native_e6f785f84a82ac31(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6f785f84a82ac31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6f785f84a82ac31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E6F785F84A82AC31, GROUP_NAME, "count_rust_5_e6f785f84a82ac31")]
    #[bench::empty(args = (0usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6f785f84a82ac31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6f785f84a82ac31)]
    fn rust_e6f785f84a82ac31(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6f785f84a82ac31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6f785f84a82ac31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6F785F84A82AC31,
        GROUP_NAME,
        "count_rust_5_e6f785f84a82ac31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6f785f84a82ac31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6f785f84a82ac31)]
    fn reference_e6f785f84a82ac31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6f785f84a82ac31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33e0fc1532305cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33E0FC1532305CF7,
        GROUP_NAME,
        "count_python_1_6_s_s_33e0fc1532305cf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33e0fc1532305cf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33e0fc1532305cf7)]
    fn native_33e0fc1532305cf7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33e0fc1532305cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33e0fc1532305cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33E0FC1532305CF7,
        GROUP_NAME,
        "count_rust_1_6_s_s_33e0fc1532305cf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33e0fc1532305cf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33e0fc1532305cf7)]
    fn rust_33e0fc1532305cf7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33e0fc1532305cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33e0fc1532305cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33E0FC1532305CF7,
        GROUP_NAME,
        "count_rust_1_6_s_s_33e0fc1532305cf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33e0fc1532305cf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33e0fc1532305cf7)]
    fn reference_33e0fc1532305cf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33e0fc1532305cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_885431c8c0fcd105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_885431C8C0FCD105,
        GROUP_NAME,
        "count_python_s_a_za_z_885431c8c0fcd105"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::zero_run(args = (7usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::space_run(args = (8usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::newline_run(args = (9usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::alternating(args = (10usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_885431c8c0fcd105)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_885431c8c0fcd105)]
    fn native_885431c8c0fcd105(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_885431c8c0fcd105"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_885431c8c0fcd105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_885431C8C0FCD105,
        GROUP_NAME,
        "count_rust_s_a_za_z_885431c8c0fcd105"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::space_run(args = (8usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::alternating(args = (10usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_885431c8c0fcd105)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_885431c8c0fcd105)]
    fn rust_885431c8c0fcd105(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_885431c8c0fcd105"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_885431c8c0fcd105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_885431C8C0FCD105,
        GROUP_NAME,
        "count_rust_s_a_za_z_885431c8c0fcd105"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_885431c8c0fcd105)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_885431c8c0fcd105)]
    fn reference_885431c8c0fcd105(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_885431c8c0fcd105"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8d0bc6aa05e9674(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B8D0BC6AA05E9674, GROUP_NAME, "count_python_d_b8d0bc6aa05e9674")]
    #[bench::empty(args = (0usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8d0bc6aa05e9674)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8d0bc6aa05e9674)]
    fn native_b8d0bc6aa05e9674(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8d0bc6aa05e9674"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8d0bc6aa05e9674(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B8D0BC6AA05E9674, GROUP_NAME, "count_rust_d_b8d0bc6aa05e9674")]
    #[bench::empty(args = (0usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8d0bc6aa05e9674)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8d0bc6aa05e9674)]
    fn rust_b8d0bc6aa05e9674(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8d0bc6aa05e9674"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8d0bc6aa05e9674(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8D0BC6AA05E9674,
        GROUP_NAME,
        "count_rust_d_b8d0bc6aa05e9674"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8d0bc6aa05e9674)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8d0bc6aa05e9674)]
    fn reference_b8d0bc6aa05e9674(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8d0bc6aa05e9674"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8bf5dbcf62f9379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8BF5DBCF62F9379,
        GROUP_NAME,
        "count_python_fturbfturb_b8bf5dbcf62f9379"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8bf5dbcf62f9379)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8bf5dbcf62f9379)]
    fn native_b8bf5dbcf62f9379(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8bf5dbcf62f9379"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8bf5dbcf62f9379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8BF5DBCF62F9379,
        GROUP_NAME,
        "count_rust_fturbfturb_b8bf5dbcf62f9379"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8bf5dbcf62f9379)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8bf5dbcf62f9379)]
    fn rust_b8bf5dbcf62f9379(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8bf5dbcf62f9379"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8bf5dbcf62f9379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8BF5DBCF62F9379,
        GROUP_NAME,
        "count_rust_fturbfturb_b8bf5dbcf62f9379"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8bf5dbcf62f9379)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8bf5dbcf62f9379)]
    fn reference_b8bf5dbcf62f9379(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8bf5dbcf62f9379"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0889c08975ca2bc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0889C08975CA2BC5,
        GROUP_NAME,
        "count_python_s_w_0889c08975ca2bc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0889c08975ca2bc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0889c08975ca2bc5)]
    fn native_0889c08975ca2bc5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0889c08975ca2bc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0889c08975ca2bc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0889C08975CA2BC5, GROUP_NAME, "count_rust_s_w_0889c08975ca2bc5")]
    #[bench::empty(args = (0usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0889c08975ca2bc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0889c08975ca2bc5)]
    fn rust_0889c08975ca2bc5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0889c08975ca2bc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0889c08975ca2bc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0889C08975CA2BC5,
        GROUP_NAME,
        "count_rust_s_w_0889c08975ca2bc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0889c08975ca2bc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0889c08975ca2bc5)]
    fn reference_0889c08975ca2bc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0889c08975ca2bc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a9c00c090c74c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6A9C00C090C74C54, GROUP_NAME, "count_python_s_6a9c00c090c74c54")]
    #[bench::empty(args = (0usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a9c00c090c74c54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a9c00c090c74c54)]
    fn native_6a9c00c090c74c54(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a9c00c090c74c54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a9c00c090c74c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6A9C00C090C74C54, GROUP_NAME, "count_rust_s_6a9c00c090c74c54")]
    #[bench::empty(args = (0usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a9c00c090c74c54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a9c00c090c74c54)]
    fn rust_6a9c00c090c74c54(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a9c00c090c74c54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a9c00c090c74c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A9C00C090C74C54,
        GROUP_NAME,
        "count_rust_s_6a9c00c090c74c54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a9c00c090c74c54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a9c00c090c74c54)]
    fn reference_6a9c00c090c74c54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a9c00c090c74c54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75cfabc204ef8620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75CFABC204EF8620,
        GROUP_NAME,
        "count_python_s_s_75cfabc204ef8620"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::space_run(args = (8usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::alternating(args = (10usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75cfabc204ef8620)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75cfabc204ef8620)]
    fn native_75cfabc204ef8620(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75cfabc204ef8620"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75cfabc204ef8620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_75CFABC204EF8620, GROUP_NAME, "count_rust_s_s_75cfabc204ef8620")]
    #[bench::empty(args = (0usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75cfabc204ef8620)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75cfabc204ef8620)]
    fn rust_75cfabc204ef8620(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75cfabc204ef8620"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75cfabc204ef8620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75CFABC204EF8620,
        GROUP_NAME,
        "count_rust_s_s_75cfabc204ef8620"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75cfabc204ef8620)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75cfabc204ef8620)]
    fn reference_75cfabc204ef8620(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75cfabc204ef8620"
        );
        std::hint::black_box(result)
    }
    fn setup_native_327bf6c8ca47fb98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_327BF6C8CA47FB98,
        GROUP_NAME,
        "count_python_p_project_327bf6c8ca47fb98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::space_run(args = (8usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::alternating(args = (10usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_327bf6c8ca47fb98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_327bf6c8ca47fb98)]
    fn native_327bf6c8ca47fb98(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_327bf6c8ca47fb98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_327bf6c8ca47fb98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_327BF6C8CA47FB98,
        GROUP_NAME,
        "count_rust_p_project_327bf6c8ca47fb98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_327bf6c8ca47fb98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_327bf6c8ca47fb98)]
    fn rust_327bf6c8ca47fb98(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_327bf6c8ca47fb98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_327bf6c8ca47fb98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_327BF6C8CA47FB98,
        GROUP_NAME,
        "count_rust_p_project_327bf6c8ca47fb98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_327bf6c8ca47fb98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_327bf6c8ca47fb98)]
    fn reference_327bf6c8ca47fb98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_327bf6c8ca47fb98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94082b63a7c77345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94082B63A7C77345,
        GROUP_NAME,
        "count_python_p_bucket_94082b63a7c77345"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94082b63a7c77345)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94082b63a7c77345)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94082b63a7c77345)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94082b63a7c77345)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94082b63a7c77345)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94082b63a7c77345)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94082b63a7c77345)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94082b63a7c77345)]
    #[bench::space_run(args = (8usize), setup = setup_native_94082b63a7c77345)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94082b63a7c77345)]
    #[bench::alternating(args = (10usize), setup = setup_native_94082b63a7c77345)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94082b63a7c77345)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94082b63a7c77345)]
    fn native_94082b63a7c77345(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94082b63a7c77345"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94082b63a7c77345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94082B63A7C77345,
        GROUP_NAME,
        "count_rust_p_bucket_94082b63a7c77345"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94082b63a7c77345)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94082b63a7c77345)]
    fn rust_94082b63a7c77345(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94082b63a7c77345"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94082b63a7c77345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94082B63A7C77345,
        GROUP_NAME,
        "count_rust_p_bucket_94082b63a7c77345"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94082b63a7c77345)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94082b63a7c77345)]
    fn reference_94082b63a7c77345(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94082b63a7c77345"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a09033322922198a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A09033322922198A, GROUP_NAME, "count_python_s_a09033322922198a")]
    #[bench::empty(args = (0usize), setup = setup_native_a09033322922198a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a09033322922198a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a09033322922198a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a09033322922198a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a09033322922198a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a09033322922198a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a09033322922198a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a09033322922198a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a09033322922198a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a09033322922198a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a09033322922198a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a09033322922198a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a09033322922198a)]
    fn native_a09033322922198a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a09033322922198a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a09033322922198a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A09033322922198A, GROUP_NAME, "count_rust_s_a09033322922198a")]
    #[bench::empty(args = (0usize), setup = setup_rust_a09033322922198a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a09033322922198a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a09033322922198a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a09033322922198a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a09033322922198a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a09033322922198a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a09033322922198a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a09033322922198a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a09033322922198a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a09033322922198a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a09033322922198a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a09033322922198a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a09033322922198a)]
    fn rust_a09033322922198a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a09033322922198a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a09033322922198a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A09033322922198A,
        GROUP_NAME,
        "count_rust_s_a09033322922198a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a09033322922198a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a09033322922198a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a09033322922198a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a09033322922198a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a09033322922198a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a09033322922198a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a09033322922198a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a09033322922198a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a09033322922198a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a09033322922198a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a09033322922198a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a09033322922198a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a09033322922198a)]
    fn reference_a09033322922198a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a09033322922198a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_279ff8c6216eb814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_279FF8C6216EB814,
        GROUP_NAME,
        "count_python_postcompile_s_279ff8c6216eb814"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::space_run(args = (8usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::alternating(args = (10usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_279ff8c6216eb814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_279ff8c6216eb814)]
    fn native_279ff8c6216eb814(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_279ff8c6216eb814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_279ff8c6216eb814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_279FF8C6216EB814,
        GROUP_NAME,
        "count_rust_postcompile_s_279ff8c6216eb814"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_279ff8c6216eb814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_279ff8c6216eb814)]
    fn rust_279ff8c6216eb814(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_279ff8c6216eb814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_279ff8c6216eb814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_279FF8C6216EB814,
        GROUP_NAME,
        "count_rust_postcompile_s_279ff8c6216eb814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_279ff8c6216eb814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_279ff8c6216eb814)]
    fn reference_279ff8c6216eb814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_279ff8c6216eb814"
        );
        std::hint::black_box(result)
    }
    fn setup_native_649d6d231f6d4179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_649D6D231F6D4179,
        GROUP_NAME,
        "count_python_p_package_p_version_649d6d231f6d4179"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::zero_run(args = (7usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::space_run(args = (8usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::newline_run(args = (9usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::alternating(args = (10usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_649d6d231f6d4179)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_649d6d231f6d4179)]
    fn native_649d6d231f6d4179(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_649d6d231f6d4179"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_649d6d231f6d4179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_649D6D231F6D4179,
        GROUP_NAME,
        "count_rust_p_package_p_version_649d6d231f6d4179"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::space_run(args = (8usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::alternating(args = (10usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_649d6d231f6d4179)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_649d6d231f6d4179)]
    fn rust_649d6d231f6d4179(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_649d6d231f6d4179"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_649d6d231f6d4179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_649D6D231F6D4179,
        GROUP_NAME,
        "count_rust_p_package_p_version_649d6d231f6d4179"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_649d6d231f6d4179)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_649d6d231f6d4179)]
    fn reference_649d6d231f6d4179(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_649d6d231f6d4179"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb612a2b007e0a8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB612A2B007E0A8A,
        GROUP_NAME,
        "count_python_p_path_0_9_eb612a2b007e0a8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb612a2b007e0a8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb612a2b007e0a8a)]
    fn native_eb612a2b007e0a8a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb612a2b007e0a8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb612a2b007e0a8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB612A2B007E0A8A,
        GROUP_NAME,
        "count_rust_p_path_0_9_eb612a2b007e0a8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb612a2b007e0a8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb612a2b007e0a8a)]
    fn rust_eb612a2b007e0a8a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb612a2b007e0a8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb612a2b007e0a8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB612A2B007E0A8A,
        GROUP_NAME,
        "count_rust_p_path_0_9_eb612a2b007e0a8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb612a2b007e0a8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb612a2b007e0a8a)]
    fn reference_eb612a2b007e0a8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb612a2b007e0a8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d387f68a1820742c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D387F68A1820742C,
        GROUP_NAME,
        "count_python_p_path_0_9_d387f68a1820742c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d387f68a1820742c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d387f68a1820742c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d387f68a1820742c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d387f68a1820742c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d387f68a1820742c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d387f68a1820742c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d387f68a1820742c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d387f68a1820742c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d387f68a1820742c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d387f68a1820742c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d387f68a1820742c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d387f68a1820742c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d387f68a1820742c)]
    fn native_d387f68a1820742c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d387f68a1820742c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d387f68a1820742c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D387F68A1820742C,
        GROUP_NAME,
        "count_rust_p_path_0_9_d387f68a1820742c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d387f68a1820742c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d387f68a1820742c)]
    fn rust_d387f68a1820742c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d387f68a1820742c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d387f68a1820742c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D387F68A1820742C,
        GROUP_NAME,
        "count_rust_p_path_0_9_d387f68a1820742c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d387f68a1820742c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d387f68a1820742c)]
    fn reference_d387f68a1820742c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d387f68a1820742c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05c0ec2588d94b59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05C0EC2588D94B59,
        GROUP_NAME,
        "count_python_s_s_autosummary_s_05c0ec2588d94b59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::space_run(args = (8usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::alternating(args = (10usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05c0ec2588d94b59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05c0ec2588d94b59)]
    fn native_05c0ec2588d94b59(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05c0ec2588d94b59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05c0ec2588d94b59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05C0EC2588D94B59,
        GROUP_NAME,
        "count_rust_s_s_autosummary_s_05c0ec2588d94b59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05c0ec2588d94b59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05c0ec2588d94b59)]
    fn rust_05c0ec2588d94b59(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05c0ec2588d94b59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05c0ec2588d94b59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05C0EC2588D94B59,
        GROUP_NAME,
        "count_rust_s_s_autosummary_s_05c0ec2588d94b59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05c0ec2588d94b59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05c0ec2588d94b59)]
    fn reference_05c0ec2588d94b59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05c0ec2588d94b59"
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
                criterion::BenchmarkId::new(NATIVE_645A240F3C059CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_645a240f3c059cb5(regime);
                    bencher.iter(|| native_645a240f3c059cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_645A240F3C059CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_645a240f3c059cb5(regime);
                    bencher.iter(|| rust_645a240f3c059cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_645A240F3C059CB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_645a240f3c059cb5(regime);
                    bencher.iter(|| reference_645a240f3c059cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3896094FCEC30CF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3896094fcec30cf2(regime);
                    bencher.iter(|| native_3896094fcec30cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3896094FCEC30CF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3896094fcec30cf2(regime);
                    bencher.iter(|| rust_3896094fcec30cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3896094FCEC30CF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3896094fcec30cf2(regime);
                    bencher.iter(|| reference_3896094fcec30cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A573217E0B801BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a573217e0b801bc(regime);
                    bencher.iter(|| native_6a573217e0b801bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A573217E0B801BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a573217e0b801bc(regime);
                    bencher.iter(|| rust_6a573217e0b801bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A573217E0B801BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a573217e0b801bc(regime);
                    bencher.iter(|| reference_6a573217e0b801bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26A6844DD2D97D25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26a6844dd2d97d25(regime);
                    bencher.iter(|| native_26a6844dd2d97d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26A6844DD2D97D25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26a6844dd2d97d25(regime);
                    bencher.iter(|| rust_26a6844dd2d97d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26A6844DD2D97D25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26a6844dd2d97d25(regime);
                    bencher.iter(|| reference_26a6844dd2d97d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC3029BB9A27B0B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc3029bb9a27b0b2(regime);
                    bencher.iter(|| native_bc3029bb9a27b0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC3029BB9A27B0B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc3029bb9a27b0b2(regime);
                    bencher.iter(|| rust_bc3029bb9a27b0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC3029BB9A27B0B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc3029bb9a27b0b2(regime);
                    bencher.iter(|| reference_bc3029bb9a27b0b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04A07BA21B1EE474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04a07ba21b1ee474(regime);
                    bencher.iter(|| native_04a07ba21b1ee474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04A07BA21B1EE474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04a07ba21b1ee474(regime);
                    bencher.iter(|| rust_04a07ba21b1ee474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04A07BA21B1EE474.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04a07ba21b1ee474(regime);
                    bencher.iter(|| reference_04a07ba21b1ee474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32723A4F9C83089B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32723a4f9c83089b(regime);
                    bencher.iter(|| native_32723a4f9c83089b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32723A4F9C83089B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32723a4f9c83089b(regime);
                    bencher.iter(|| rust_32723a4f9c83089b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32723A4F9C83089B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32723a4f9c83089b(regime);
                    bencher.iter(|| reference_32723a4f9c83089b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2654AA682F8B7258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2654aa682f8b7258(regime);
                    bencher.iter(|| native_2654aa682f8b7258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2654AA682F8B7258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2654aa682f8b7258(regime);
                    bencher.iter(|| rust_2654aa682f8b7258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2654AA682F8B7258.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2654aa682f8b7258(regime);
                    bencher.iter(|| reference_2654aa682f8b7258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41FA48EAF7B80AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41fa48eaf7b80aff(regime);
                    bencher.iter(|| native_41fa48eaf7b80aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41FA48EAF7B80AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41fa48eaf7b80aff(regime);
                    bencher.iter(|| rust_41fa48eaf7b80aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41FA48EAF7B80AFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41fa48eaf7b80aff(regime);
                    bencher.iter(|| reference_41fa48eaf7b80aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EAF490F29D40920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7eaf490f29d40920(regime);
                    bencher.iter(|| native_7eaf490f29d40920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EAF490F29D40920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eaf490f29d40920(regime);
                    bencher.iter(|| rust_7eaf490f29d40920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EAF490F29D40920.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eaf490f29d40920(regime);
                    bencher.iter(|| reference_7eaf490f29d40920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_215AB6F50B5DB9DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_215ab6f50b5db9de(regime);
                    bencher.iter(|| native_215ab6f50b5db9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_215AB6F50B5DB9DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_215ab6f50b5db9de(regime);
                    bencher.iter(|| rust_215ab6f50b5db9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_215AB6F50B5DB9DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_215ab6f50b5db9de(regime);
                    bencher.iter(|| reference_215ab6f50b5db9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4B12FAB38ED8AC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4b12fab38ed8ac6(regime);
                    bencher.iter(|| native_e4b12fab38ed8ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4B12FAB38ED8AC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4b12fab38ed8ac6(regime);
                    bencher.iter(|| rust_e4b12fab38ed8ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4B12FAB38ED8AC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4b12fab38ed8ac6(regime);
                    bencher.iter(|| reference_e4b12fab38ed8ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B01220987B9BC82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b01220987b9bc82(regime);
                    bencher.iter(|| native_1b01220987b9bc82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B01220987B9BC82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b01220987b9bc82(regime);
                    bencher.iter(|| rust_1b01220987b9bc82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B01220987B9BC82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b01220987b9bc82(regime);
                    bencher.iter(|| reference_1b01220987b9bc82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A2B08D7DC4244B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a2b08d7dc4244b3(regime);
                    bencher.iter(|| native_6a2b08d7dc4244b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A2B08D7DC4244B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a2b08d7dc4244b3(regime);
                    bencher.iter(|| rust_6a2b08d7dc4244b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A2B08D7DC4244B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a2b08d7dc4244b3(regime);
                    bencher.iter(|| reference_6a2b08d7dc4244b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DFEED0022EE858A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7dfeed0022ee858a(regime);
                    bencher.iter(|| native_7dfeed0022ee858a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DFEED0022EE858A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dfeed0022ee858a(regime);
                    bencher.iter(|| rust_7dfeed0022ee858a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DFEED0022EE858A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dfeed0022ee858a(regime);
                    bencher.iter(|| reference_7dfeed0022ee858a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34D997788B181F96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34d997788b181f96(regime);
                    bencher.iter(|| native_34d997788b181f96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34D997788B181F96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34d997788b181f96(regime);
                    bencher.iter(|| rust_34d997788b181f96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34D997788B181F96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34d997788b181f96(regime);
                    bencher.iter(|| reference_34d997788b181f96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6F785F84A82AC31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6f785f84a82ac31(regime);
                    bencher.iter(|| native_e6f785f84a82ac31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6F785F84A82AC31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6f785f84a82ac31(regime);
                    bencher.iter(|| rust_e6f785f84a82ac31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6F785F84A82AC31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6f785f84a82ac31(regime);
                    bencher.iter(|| reference_e6f785f84a82ac31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33E0FC1532305CF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33e0fc1532305cf7(regime);
                    bencher.iter(|| native_33e0fc1532305cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33E0FC1532305CF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33e0fc1532305cf7(regime);
                    bencher.iter(|| rust_33e0fc1532305cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33E0FC1532305CF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33e0fc1532305cf7(regime);
                    bencher.iter(|| reference_33e0fc1532305cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_885431C8C0FCD105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_885431c8c0fcd105(regime);
                    bencher.iter(|| native_885431c8c0fcd105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_885431C8C0FCD105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_885431c8c0fcd105(regime);
                    bencher.iter(|| rust_885431c8c0fcd105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_885431C8C0FCD105.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_885431c8c0fcd105(regime);
                    bencher.iter(|| reference_885431c8c0fcd105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8D0BC6AA05E9674.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8d0bc6aa05e9674(regime);
                    bencher.iter(|| native_b8d0bc6aa05e9674(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8D0BC6AA05E9674.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8d0bc6aa05e9674(regime);
                    bencher.iter(|| rust_b8d0bc6aa05e9674(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8D0BC6AA05E9674.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8d0bc6aa05e9674(regime);
                    bencher.iter(|| reference_b8d0bc6aa05e9674(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8BF5DBCF62F9379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8bf5dbcf62f9379(regime);
                    bencher.iter(|| native_b8bf5dbcf62f9379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8BF5DBCF62F9379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8bf5dbcf62f9379(regime);
                    bencher.iter(|| rust_b8bf5dbcf62f9379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8BF5DBCF62F9379.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8bf5dbcf62f9379(regime);
                    bencher.iter(|| reference_b8bf5dbcf62f9379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0889C08975CA2BC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0889c08975ca2bc5(regime);
                    bencher.iter(|| native_0889c08975ca2bc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0889C08975CA2BC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0889c08975ca2bc5(regime);
                    bencher.iter(|| rust_0889c08975ca2bc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0889C08975CA2BC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0889c08975ca2bc5(regime);
                    bencher.iter(|| reference_0889c08975ca2bc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A9C00C090C74C54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a9c00c090c74c54(regime);
                    bencher.iter(|| native_6a9c00c090c74c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A9C00C090C74C54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a9c00c090c74c54(regime);
                    bencher.iter(|| rust_6a9c00c090c74c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A9C00C090C74C54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a9c00c090c74c54(regime);
                    bencher.iter(|| reference_6a9c00c090c74c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75CFABC204EF8620.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75cfabc204ef8620(regime);
                    bencher.iter(|| native_75cfabc204ef8620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75CFABC204EF8620.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75cfabc204ef8620(regime);
                    bencher.iter(|| rust_75cfabc204ef8620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75CFABC204EF8620.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75cfabc204ef8620(regime);
                    bencher.iter(|| reference_75cfabc204ef8620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_327BF6C8CA47FB98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_327bf6c8ca47fb98(regime);
                    bencher.iter(|| native_327bf6c8ca47fb98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_327BF6C8CA47FB98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_327bf6c8ca47fb98(regime);
                    bencher.iter(|| rust_327bf6c8ca47fb98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_327BF6C8CA47FB98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_327bf6c8ca47fb98(regime);
                    bencher.iter(|| reference_327bf6c8ca47fb98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94082B63A7C77345.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94082b63a7c77345(regime);
                    bencher.iter(|| native_94082b63a7c77345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94082B63A7C77345.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94082b63a7c77345(regime);
                    bencher.iter(|| rust_94082b63a7c77345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94082B63A7C77345.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94082b63a7c77345(regime);
                    bencher.iter(|| reference_94082b63a7c77345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A09033322922198A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a09033322922198a(regime);
                    bencher.iter(|| native_a09033322922198a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A09033322922198A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a09033322922198a(regime);
                    bencher.iter(|| rust_a09033322922198a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A09033322922198A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a09033322922198a(regime);
                    bencher.iter(|| reference_a09033322922198a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_279FF8C6216EB814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_279ff8c6216eb814(regime);
                    bencher.iter(|| native_279ff8c6216eb814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_279FF8C6216EB814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_279ff8c6216eb814(regime);
                    bencher.iter(|| rust_279ff8c6216eb814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_279FF8C6216EB814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_279ff8c6216eb814(regime);
                    bencher.iter(|| reference_279ff8c6216eb814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_649D6D231F6D4179.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_649d6d231f6d4179(regime);
                    bencher.iter(|| native_649d6d231f6d4179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_649D6D231F6D4179.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_649d6d231f6d4179(regime);
                    bencher.iter(|| rust_649d6d231f6d4179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_649D6D231F6D4179.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_649d6d231f6d4179(regime);
                    bencher.iter(|| reference_649d6d231f6d4179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB612A2B007E0A8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb612a2b007e0a8a(regime);
                    bencher.iter(|| native_eb612a2b007e0a8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB612A2B007E0A8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb612a2b007e0a8a(regime);
                    bencher.iter(|| rust_eb612a2b007e0a8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB612A2B007E0A8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb612a2b007e0a8a(regime);
                    bencher.iter(|| reference_eb612a2b007e0a8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D387F68A1820742C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d387f68a1820742c(regime);
                    bencher.iter(|| native_d387f68a1820742c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D387F68A1820742C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d387f68a1820742c(regime);
                    bencher.iter(|| rust_d387f68a1820742c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D387F68A1820742C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d387f68a1820742c(regime);
                    bencher.iter(|| reference_d387f68a1820742c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05C0EC2588D94B59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05c0ec2588d94b59(regime);
                    bencher.iter(|| native_05c0ec2588d94b59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05C0EC2588D94B59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05c0ec2588d94b59(regime);
                    bencher.iter(|| rust_05c0ec2588d94b59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05C0EC2588D94B59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05c0ec2588d94b59(regime);
                    bencher.iter(|| reference_05c0ec2588d94b59(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_645A240F3C059CB5 , RUST_645A240F3C059CB5 , REFERENCE_645A240F3C059CB5 , NATIVE_3896094FCEC30CF2 , RUST_3896094FCEC30CF2 , REFERENCE_3896094FCEC30CF2 , NATIVE_6A573217E0B801BC , RUST_6A573217E0B801BC , REFERENCE_6A573217E0B801BC , NATIVE_26A6844DD2D97D25 , RUST_26A6844DD2D97D25 , REFERENCE_26A6844DD2D97D25 , NATIVE_BC3029BB9A27B0B2 , RUST_BC3029BB9A27B0B2 , REFERENCE_BC3029BB9A27B0B2 , NATIVE_04A07BA21B1EE474 , RUST_04A07BA21B1EE474 , REFERENCE_04A07BA21B1EE474 , NATIVE_32723A4F9C83089B , RUST_32723A4F9C83089B , REFERENCE_32723A4F9C83089B , NATIVE_2654AA682F8B7258 , RUST_2654AA682F8B7258 , REFERENCE_2654AA682F8B7258 , NATIVE_41FA48EAF7B80AFF , RUST_41FA48EAF7B80AFF , REFERENCE_41FA48EAF7B80AFF , NATIVE_7EAF490F29D40920 , RUST_7EAF490F29D40920 , REFERENCE_7EAF490F29D40920 , NATIVE_215AB6F50B5DB9DE , RUST_215AB6F50B5DB9DE , REFERENCE_215AB6F50B5DB9DE , NATIVE_E4B12FAB38ED8AC6 , RUST_E4B12FAB38ED8AC6 , REFERENCE_E4B12FAB38ED8AC6 , NATIVE_1B01220987B9BC82 , RUST_1B01220987B9BC82 , REFERENCE_1B01220987B9BC82 , NATIVE_6A2B08D7DC4244B3 , RUST_6A2B08D7DC4244B3 , REFERENCE_6A2B08D7DC4244B3 , NATIVE_7DFEED0022EE858A , RUST_7DFEED0022EE858A , REFERENCE_7DFEED0022EE858A , NATIVE_34D997788B181F96 , RUST_34D997788B181F96 , REFERENCE_34D997788B181F96 , NATIVE_E6F785F84A82AC31 , RUST_E6F785F84A82AC31 , REFERENCE_E6F785F84A82AC31 , NATIVE_33E0FC1532305CF7 , RUST_33E0FC1532305CF7 , REFERENCE_33E0FC1532305CF7 , NATIVE_885431C8C0FCD105 , RUST_885431C8C0FCD105 , REFERENCE_885431C8C0FCD105 , NATIVE_B8D0BC6AA05E9674 , RUST_B8D0BC6AA05E9674 , REFERENCE_B8D0BC6AA05E9674 , NATIVE_B8BF5DBCF62F9379 , RUST_B8BF5DBCF62F9379 , REFERENCE_B8BF5DBCF62F9379 , NATIVE_0889C08975CA2BC5 , RUST_0889C08975CA2BC5 , REFERENCE_0889C08975CA2BC5 , NATIVE_6A9C00C090C74C54 , RUST_6A9C00C090C74C54 , REFERENCE_6A9C00C090C74C54 , NATIVE_75CFABC204EF8620 , RUST_75CFABC204EF8620 , REFERENCE_75CFABC204EF8620 , NATIVE_327BF6C8CA47FB98 , RUST_327BF6C8CA47FB98 , REFERENCE_327BF6C8CA47FB98 , NATIVE_94082B63A7C77345 , RUST_94082B63A7C77345 , REFERENCE_94082B63A7C77345 , NATIVE_A09033322922198A , RUST_A09033322922198A , REFERENCE_A09033322922198A , NATIVE_279FF8C6216EB814 , RUST_279FF8C6216EB814 , REFERENCE_279FF8C6216EB814 , NATIVE_649D6D231F6D4179 , RUST_649D6D231F6D4179 , REFERENCE_649D6D231F6D4179 , NATIVE_EB612A2B007E0A8A , RUST_EB612A2B007E0A8A , REFERENCE_EB612A2B007E0A8A , NATIVE_D387F68A1820742C , RUST_D387F68A1820742C , REFERENCE_D387F68A1820742C , NATIVE_05C0EC2588D94B59 , RUST_05C0EC2588D94B59 , REFERENCE_05C0EC2588D94B59] , } , } ,);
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
