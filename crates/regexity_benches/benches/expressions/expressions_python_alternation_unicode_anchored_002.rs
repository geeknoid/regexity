//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_anchored_002";
regexity::regex!(Native0, "^__(TTSg|T0.*T[gG]q?[0-9])", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^__(TTSg|T0.*T[gG]q?[0-9])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^__(TTSf|T0.*Tfq?[0-9])", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^__(TTSf|T0.*Tfq?[0-9])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^__(Tw|T0.*w..$)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^__(Tw|T0.*w..$)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^:meta \\s*hide-value:( +|$)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^:meta \\s*hide-value:( +|$)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^\\.\\.\\s*format\\s*:\\s*(on|off)\\s*$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^\\.\\.\\s*format\\s*:\\s*(on|off)\\s*$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\{\\{\\s*(?:Dimension|TimeDimension|Entity|Metric)\\s*\\(",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^\\{\\{\\s*(?:Dimension|TimeDimension|Entity|Metric)\\s*\\(",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:(\\d+)(?:a|b|c)?|(MariaDB\\w*))$",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?:(\\d+)(?:a|b|c)?|(MariaDB\\w*))$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\S+: +U |^$|^\\S+:$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\S+: +U |^$|^\\S+:$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^\\dD$|^(IMAX|4DX|Dolby|ScreenX|D-BOX|LUXE|iSense|HFR|Laser|PLF|annisk)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^\\dD$|^(IMAX|4DX|Dolby|ScreenX|D-BOX|LUXE|iSense|HFR|Laser|PLF|annisk)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^/.*|^[a-zA-Z].*|^[0-9].*", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^/.*|^[a-zA-Z].*|^[0-9].*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:\\d+|[\\da-fA-F]{8}-?[\\da-fA-F]{4}-?[\\da-fA-F]{4}-?[\\da-fA-F]{4}-?[\\da-fA-F]{12})$",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?:\\d+|[\\da-fA-F]{8}-?[\\da-fA-F]{4}-?[\\da-fA-F]{4}-?[\\da-fA-F]{4}-?[\\da-fA-F]{12})$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?:application/|[\\w.-]+/[\\w.+-]+?\\+)json$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?:application/|[\\w.-]+/[\\w.+-]+?\\+)json$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?:btree|hash|gist|gin|[\\w_]+)$",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(?:btree|hash|gist|gin|[\\w_]+)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?:Sun|Mon|Tue|Wed|Thu|Fri|Sat)[a-z]*,?\\s*",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?:Sun|Mon|Tue|Wed|Thu|Fri|Sat)[a-z]*,?\\s*",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\b([A-Za-z_][A-Za-z0-9_]*(?:key|secret|token|password|signature)[A-Za-z0-9_]*)\\s*[:=]\\s*(\\S+)",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\b([A-Za-z_][A-Za-z0-9_]*(?:key|secret|token|password|signature)[A-Za-z0-9_]*)\\s*[:=]\\s*(\\S+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\b(MBED.+?|PSA)_[A-Z0-9_]*", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\b(MBED.+?|PSA)_[A-Z0-9_]*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(Bearer|Basic|Token)\\s+[A-Za-z0-9._\\-+/=]{8,}",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b(Bearer|Basic|Token)\\s+[A-Za-z0-9._\\-+/=]{8,}",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\bselected_(int|real)_kind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\bselected_(int|real)_kind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\bbefore this \\w+ (?:existed|exists|was|were|went live|declared|landed|shipped)\\b|\\bbefore this (?:change|commit|PR|diff)\\b",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\bbefore this \\w+ (?:existed|exists|was|were|went live|declared|landed|shipped)\\b|\\bbefore this (?:change|commit|PR|diff)\\b",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\bnow\\(\\d+\\)|\\bcurrent_timestamp\\(\\d+\\)",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\bnow\\(\\d+\\)|\\bcurrent_timestamp\\(\\d+\\)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\bBEGIN\\s+SYSTEM\\b|\\bEND\\s+SYSTEM\\b",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\bBEGIN\\s+SYSTEM\\b|\\bEND\\s+SYSTEM\\b",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\babstract\\s+record\\b|\\bpublic\\s+T\\s+Match<T>",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\babstract\\s+record\\b|\\bpublic\\s+T\\s+Match<T>",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\b(?:repository|_repository|userRepository|feePlanRepository)\\s*\\.\\s*(?:Add|Create|Insert|Update|Delete|Remove|Save|Assign|Return|Mark|Reset|Restore)[A-Za-z0-9_]*\\s*\\(",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\b(?:repository|_repository|userRepository|feePlanRepository)\\s*\\.\\s*(?:Add|Create|Insert|Update|Delete|Remove|Save|Assign|Return|Mark|Reset|Restore)[A-Za-z0-9_]*\\s*\\(",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\b(?:in|of|from|within|to|on|for|by)\\s*$",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\b(?:in|of|from|within|to|on|for|by)\\s*$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\b(?:is|are|was|were|be|been|being|not|also|only|can be|could be|to be)\\s+used to\\b",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\b(?:is|are|was|were|be|been|being|not|also|only|can be|could be|to be)\\s+used to\\b",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\S+\\s+(O|[IB]-\\S+)$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\S+\\s+(O|[IB]-\\S+)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[ \\t]*\\n?[ \\t]*([^\\s]+)(?:\\s|$)",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "[ \\t]*\\n?[ \\t]*([^\\s]+)(?:\\s|$)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, ".*(\\.ipy|\\.ipynb|\\.py[w]?)$", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, ".*(\\.ipy|\\.ipynb|\\.py[w]?)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, ".*\\.(htm|html)$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, ".*\\.(htm|html)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "[^\\r\\n]*(?:\\r\\n|[\\r\\n]|\\z)",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[^\\r\\n]*(?:\\r\\n|[\\r\\n]|\\z)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\(?cherry(?:\\-| )picked from(?: ?commit|) (?P<hash>\\w+)(?:\\)|\\.|$)",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\(?cherry(?:\\-| )picked from(?: ?commit|) (?P<hash>\\w+)(?:\\)|\\.|$)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "/(?P<path>ansible_collections/[^/]+/[^/]+/plugins/modules/.*)\\.(py|ps1)$",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "/(?P<path>ansible_collections/[^/]+/[^/]+/plugins/modules/.*)\\.(py|ps1)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15434usize,
        id: "66e554cc694f76b6",
        pattern: "^__(TTSg|T0.*T[gG]q?[0-9])",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L32",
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
        index: 15436usize,
        id: "878988a38a83b37d",
        pattern: "^__(TTSf|T0.*Tfq?[0-9])",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L34",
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
        index: 15431usize,
        id: "c66994adc5a995fa",
        pattern: "^__(Tw|T0.*w..$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L27",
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
        index: 10549usize,
        id: "d97963fbc66fde99",
        pattern: "^:meta \\s*hide-value:( +|$)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autodoc/_dynamic/_loader.py#L54",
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
        index: 11792usize,
        id: "f5c3108674bde10d",
        pattern: "^\\.\\.\\s*format\\s*:\\s*(on|off)\\s*$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L132",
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
        index: 15331usize,
        id: "0557cd1b679af00b",
        pattern: "^\\{\\{\\s*(?:Dimension|TimeDimension|Entity|Metric)\\s*\\(",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L1182",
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
        index: 9043usize,
        id: "7b75e745722917a6",
        pattern: "^(?:(\\d+)(?:a|b|c)?|(MariaDB\\w*))$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mysql/base.py#L2904",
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
        index: 15269usize,
        id: "aa28bdd1727c6341",
        pattern: "^\\S+: +U |^$|^\\S+:$",
        engine: "Python re",
        url: "https://github.com/ruuvi/ruuvi.gateway_esp.c/blob/3530e6e650a07c6bec5a7a6a9974fcd279f5cd96/components/mbedtls/mbedtls/tests/scripts/check_names.py#L754",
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
        index: 15128usize,
        id: "a31a128d85b5ada9",
        pattern: "^\\dD$|^(IMAX|4DX|Dolby|ScreenX|D-BOX|LUXE|iSense|HFR|Laser|PLF|annisk)",
        engine: "Python re",
        url: "https://github.com/tmu-k/finnkino-schedule/blob/f0c211e325154786b3afe543eb857bc00f61b155/generate.py#L60",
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
        index: 10439usize,
        id: "21611377dfe4a57e",
        pattern: "^/.*|^[a-zA-Z].*|^[0-9].*",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/aix.py#L237",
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
        index: 9218usize,
        id: "3088f2f34691ad15",
        pattern: "^(?:\\d+|[\\da-fA-F]{8}-?[\\da-fA-F]{4}-?[\\da-fA-F]{4}-?[\\da-fA-F]{4}-?[\\da-fA-F]{12})$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L360",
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
        index: 9238usize,
        id: "8a2ca52ff5ac55aa",
        pattern: "^(?:application/|[\\w.-]+/[\\w.+-]+?\\+)json$",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/helpers.py#L158",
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
        index: 9248usize,
        id: "7d76cb5181906fa3",
        pattern: "^(?:btree|hash|gist|gin|[\\w_]+)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L1965",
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
        index: 9124usize,
        id: "55684c8427a8e4af",
        pattern: "^(?:Sun|Mon|Tue|Wed|Thu|Fri|Sat)[a-z]*,?\\s*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L210",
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
        index: 15110usize,
        id: "9487b39d3d8a49e2",
        pattern: "\\b([A-Za-z_][A-Za-z0-9_]*(?:key|secret|token|password|signature)[A-Za-z0-9_]*)\\s*[:=]\\s*(\\S+)",
        engine: "Python re",
        url: "https://github.com/Haripratiik/prediction-market-trading-engine/blob/1f948c7b03f9d30dadbbe8dd27be1a6c8ea7bb21/monitor/alerts.py#L55",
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
        index: 15267usize,
        id: "fa65a1020487663e",
        pattern: "\\b(MBED.+?|PSA)_[A-Z0-9_]*",
        engine: "Python re",
        url: "https://github.com/ruuvi/ruuvi.gateway_esp.c/blob/3530e6e650a07c6bec5a7a6a9974fcd279f5cd96/components/mbedtls/mbedtls/tests/scripts/check_names.py#L426",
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
        index: 15109usize,
        id: "27047acfbac8cd71",
        pattern: "\\b(Bearer|Basic|Token)\\s+[A-Za-z0-9._\\-+/=]{8,}",
        engine: "Python re",
        url: "https://github.com/Haripratiik/prediction-market-trading-engine/blob/1f948c7b03f9d30dadbbe8dd27be1a6c8ea7bb21/monitor/alerts.py#L52",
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
        index: 7971usize,
        id: "846be3bc667a1b4d",
        pattern: "\\bselected_(int|real)_kind\\s*\\(\\s*(?P<value>.*)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L2462",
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
        index: 15300usize,
        id: "7a962e40380b02d2",
        pattern: "\\bbefore this \\w+ (?:existed|exists|was|were|went live|declared|landed|shipped)\\b|\\bbefore this (?:change|commit|PR|diff)\\b",
        engine: "Python re",
        url: "https://github.com/be-wise-be-kind/thai-lint/blob/515a7b1361360ce7c1a0e0d9372109dab00db536/src/linters/file_header/antecedent_detector.py#L31",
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
        index: 7941usize,
        id: "2bc18186c92f7bbd",
        pattern: "\\bnow\\(\\d+\\)|\\bcurrent_timestamp\\(\\d+\\)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mysql/base.py#L2106",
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
        index: 15587usize,
        id: "4932e1e1c1c192b3",
        pattern: "\\bBEGIN\\s+SYSTEM\\b|\\bEND\\s+SYSTEM\\b",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L31",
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
        index: 15489usize,
        id: "73b3f16e8e22e4a2",
        pattern: "\\babstract\\s+record\\b|\\bpublic\\s+T\\s+Match<T>",
        engine: "Python re",
        url: "https://github.com/causa-prima/mahl/blob/a60fe83defa9c0aca85ee8a990cc1e97c5bd896f/.claude/hooks/checks/primitives.py#L42",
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
        index: 15107usize,
        id: "9477cd601d936ed6",
        pattern: "\\b(?:repository|_repository|userRepository|feePlanRepository)\\s*\\.\\s*(?:Add|Create|Insert|Update|Delete|Remove|Save|Assign|Return|Mark|Reset|Restore)[A-Za-z0-9_]*\\s*\\(",
        engine: "Python re",
        url: "https://github.com/muhannad2080/SchoolSystem/blob/7176864034c3bacdc0ecf8556a45b1bdb6372d00/tools/verify_service_audit_coverage.py#L7",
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
        index: 15351usize,
        id: "d6558d9673f66aa1",
        pattern: "\\b(?:in|of|from|within|to|on|for|by)\\s*$",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L545",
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
        index: 15301usize,
        id: "214ce288aca8bf46",
        pattern: "\\b(?:is|are|was|were|be|been|being|not|also|only|can be|could be|to be)\\s+used to\\b",
        engine: "Python re",
        url: "https://github.com/be-wise-be-kind/thai-lint/blob/515a7b1361360ce7c1a0e0d9372109dab00db536/src/linters/file_header/antecedent_detector.py#L37",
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
        index: 7300usize,
        id: "fbbb9d427682594f",
        pattern: "\\S+\\s+(O|[IB]-\\S+)$",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/cli/convert.py#L214",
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
        index: 15462usize,
        id: "5919b5efb0ff52dc",
        pattern: "[ \\t]*\\n?[ \\t]*([^\\s]+)(?:\\s|$)",
        engine: "Python re",
        url: "https://github.com/sunandha2/salary-truth-hyderabad/blob/e33c4faade8f55cb407d9734b939660ab6695b73/venv/Lib/site-packages/mistune/helpers.py#L14",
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
        index: 3431usize,
        id: "5438d540cdfc5331",
        pattern: ".*(\\.ipy|\\.ipynb|\\.py[w]?)$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completerlib.py#L58",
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
        index: 3482usize,
        id: "1a1f3a6f588a3a7c",
        pattern: ".*\\.(htm|html)$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/factory.py#L239",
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
        index: 6000usize,
        id: "db82a26be1d06dd1",
        pattern: "[^\\r\\n]*(?:\\r\\n|[\\r\\n]|\\z)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/csv.py#L326",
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
        index: 6504usize,
        id: "6a2c485ef99ee8db",
        pattern: "\\(?cherry(?:\\-| )picked from(?: ?commit|) (?P<hash>\\w+)(?:\\)|\\.|$)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/backport/backport_of_line_adder.py#L30",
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
        index: 3571usize,
        id: "6f8cd3e0dd6db1b3",
        pattern: "/(?P<path>ansible_collections/[^/]+/[^/]+/plugins/modules/.*)\\.(py|ps1)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/executor/module_common.py#L153",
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
    fn setup_rust_66e554cc694f76b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66E554CC694F76B6,
        GROUP_NAME,
        "count_rust_ttsg_t0_t_gg_66e554cc694f76b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66e554cc694f76b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66e554cc694f76b6)]
    fn rust_66e554cc694f76b6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66e554cc694f76b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66e554cc694f76b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66E554CC694F76B6,
        GROUP_NAME,
        "count_rust_ttsg_t0_t_gg_66e554cc694f76b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66e554cc694f76b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66e554cc694f76b6)]
    fn reference_66e554cc694f76b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66e554cc694f76b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_878988a38a83b37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_878988A38A83B37D,
        GROUP_NAME,
        "count_rust_ttsf_t0_tfq_0_878988a38a83b37d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_878988a38a83b37d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_878988a38a83b37d)]
    fn rust_878988a38a83b37d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_878988a38a83b37d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_878988a38a83b37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_878988A38A83B37D,
        GROUP_NAME,
        "count_rust_ttsf_t0_tfq_0_878988a38a83b37d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_878988a38a83b37d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_878988a38a83b37d)]
    fn reference_878988a38a83b37d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_878988a38a83b37d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c66994adc5a995fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C66994ADC5A995FA,
        GROUP_NAME,
        "count_python_tw_t0_w_c66994adc5a995fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c66994adc5a995fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c66994adc5a995fa)]
    fn native_c66994adc5a995fa(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c66994adc5a995fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c66994adc5a995fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C66994ADC5A995FA,
        GROUP_NAME,
        "count_rust_tw_t0_w_c66994adc5a995fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c66994adc5a995fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c66994adc5a995fa)]
    fn rust_c66994adc5a995fa(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c66994adc5a995fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c66994adc5a995fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C66994ADC5A995FA,
        GROUP_NAME,
        "count_rust_tw_t0_w_c66994adc5a995fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c66994adc5a995fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c66994adc5a995fa)]
    fn reference_c66994adc5a995fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c66994adc5a995fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d97963fbc66fde99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D97963FBC66FDE99,
        GROUP_NAME,
        "count_python_meta_s_hide_value_d97963fbc66fde99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::space_run(args = (8usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::alternating(args = (10usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d97963fbc66fde99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d97963fbc66fde99)]
    fn native_d97963fbc66fde99(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d97963fbc66fde99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d97963fbc66fde99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D97963FBC66FDE99,
        GROUP_NAME,
        "count_rust_meta_s_hide_value_d97963fbc66fde99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d97963fbc66fde99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d97963fbc66fde99)]
    fn rust_d97963fbc66fde99(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d97963fbc66fde99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d97963fbc66fde99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D97963FBC66FDE99,
        GROUP_NAME,
        "count_rust_meta_s_hide_value_d97963fbc66fde99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d97963fbc66fde99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d97963fbc66fde99)]
    fn reference_d97963fbc66fde99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d97963fbc66fde99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5c3108674bde10d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5C3108674BDE10D,
        GROUP_NAME,
        "count_python_s_format_s_s_f5c3108674bde10d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5c3108674bde10d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5c3108674bde10d)]
    fn native_f5c3108674bde10d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5c3108674bde10d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5c3108674bde10d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5C3108674BDE10D,
        GROUP_NAME,
        "count_rust_s_format_s_s_f5c3108674bde10d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5c3108674bde10d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5c3108674bde10d)]
    fn rust_f5c3108674bde10d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5c3108674bde10d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5c3108674bde10d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5C3108674BDE10D,
        GROUP_NAME,
        "count_rust_s_format_s_s_f5c3108674bde10d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5c3108674bde10d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5c3108674bde10d)]
    fn reference_f5c3108674bde10d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5c3108674bde10d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0557cd1b679af00b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0557CD1B679AF00B,
        GROUP_NAME,
        "count_python_s_dimension_timedimension_en_0557cd1b679af00b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0557cd1b679af00b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0557cd1b679af00b)]
    fn native_0557cd1b679af00b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0557cd1b679af00b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0557cd1b679af00b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0557CD1B679AF00B,
        GROUP_NAME,
        "count_rust_s_dimension_timedimension_en_0557cd1b679af00b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0557cd1b679af00b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0557cd1b679af00b)]
    fn rust_0557cd1b679af00b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0557cd1b679af00b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0557cd1b679af00b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0557CD1B679AF00B,
        GROUP_NAME,
        "count_rust_s_dimension_timedimension_en_0557cd1b679af00b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0557cd1b679af00b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0557cd1b679af00b)]
    fn reference_0557cd1b679af00b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0557cd1b679af00b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b75e745722917a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B75E745722917A6,
        GROUP_NAME,
        "count_python_d_a_b_c_7b75e745722917a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b75e745722917a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b75e745722917a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b75e745722917a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b75e745722917a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b75e745722917a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b75e745722917a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b75e745722917a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b75e745722917a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b75e745722917a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b75e745722917a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b75e745722917a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b75e745722917a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b75e745722917a6)]
    fn native_7b75e745722917a6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b75e745722917a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b75e745722917a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B75E745722917A6,
        GROUP_NAME,
        "count_rust_d_a_b_c_7b75e745722917a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b75e745722917a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b75e745722917a6)]
    fn rust_7b75e745722917a6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b75e745722917a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b75e745722917a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B75E745722917A6,
        GROUP_NAME,
        "count_rust_d_a_b_c_7b75e745722917a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b75e745722917a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b75e745722917a6)]
    fn reference_7b75e745722917a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b75e745722917a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa28bdd1727c6341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA28BDD1727C6341,
        GROUP_NAME,
        "count_python_s_u_s_aa28bdd1727c6341"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa28bdd1727c6341)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa28bdd1727c6341)]
    fn native_aa28bdd1727c6341(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa28bdd1727c6341"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa28bdd1727c6341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA28BDD1727C6341, GROUP_NAME, "count_rust_s_u_s_aa28bdd1727c6341")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa28bdd1727c6341)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa28bdd1727c6341)]
    fn rust_aa28bdd1727c6341(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa28bdd1727c6341"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa28bdd1727c6341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA28BDD1727C6341,
        GROUP_NAME,
        "count_rust_s_u_s_aa28bdd1727c6341"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa28bdd1727c6341)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa28bdd1727c6341)]
    fn reference_aa28bdd1727c6341(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa28bdd1727c6341"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a31a128d85b5ada9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A31A128D85B5ADA9,
        GROUP_NAME,
        "count_python_dd_imax_4dx_dolby_a31a128d85b5ada9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a31a128d85b5ada9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a31a128d85b5ada9)]
    fn native_a31a128d85b5ada9(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a31a128d85b5ada9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a31a128d85b5ada9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A31A128D85B5ADA9,
        GROUP_NAME,
        "count_rust_dd_imax_4dx_dolby_a31a128d85b5ada9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a31a128d85b5ada9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a31a128d85b5ada9)]
    fn rust_a31a128d85b5ada9(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a31a128d85b5ada9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a31a128d85b5ada9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A31A128D85B5ADA9,
        GROUP_NAME,
        "count_rust_dd_imax_4dx_dolby_a31a128d85b5ada9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a31a128d85b5ada9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a31a128d85b5ada9)]
    fn reference_a31a128d85b5ada9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a31a128d85b5ada9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21611377dfe4a57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21611377DFE4A57E,
        GROUP_NAME,
        "count_rust_a_za_z_0_21611377dfe4a57e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21611377dfe4a57e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21611377dfe4a57e)]
    fn rust_21611377dfe4a57e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21611377dfe4a57e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21611377dfe4a57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21611377DFE4A57E,
        GROUP_NAME,
        "count_rust_a_za_z_0_21611377dfe4a57e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21611377dfe4a57e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21611377dfe4a57e)]
    fn reference_21611377dfe4a57e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21611377dfe4a57e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3088f2f34691ad15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3088F2F34691AD15,
        GROUP_NAME,
        "count_python_d_da_fa_f_3088f2f34691ad15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::space_run(args = (8usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::alternating(args = (10usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3088f2f34691ad15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3088f2f34691ad15)]
    fn native_3088f2f34691ad15(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3088f2f34691ad15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3088f2f34691ad15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3088F2F34691AD15,
        GROUP_NAME,
        "count_rust_d_da_fa_f_3088f2f34691ad15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3088f2f34691ad15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3088f2f34691ad15)]
    fn rust_3088f2f34691ad15(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3088f2f34691ad15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3088f2f34691ad15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3088F2F34691AD15,
        GROUP_NAME,
        "count_rust_d_da_fa_f_3088f2f34691ad15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3088f2f34691ad15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3088f2f34691ad15)]
    fn reference_3088f2f34691ad15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3088f2f34691ad15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a2ca52ff5ac55aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A2CA52FF5AC55AA,
        GROUP_NAME,
        "count_python_application_w_w_json_8a2ca52ff5ac55aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a2ca52ff5ac55aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a2ca52ff5ac55aa)]
    fn native_8a2ca52ff5ac55aa(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a2ca52ff5ac55aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a2ca52ff5ac55aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A2CA52FF5AC55AA,
        GROUP_NAME,
        "count_rust_application_w_w_json_8a2ca52ff5ac55aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a2ca52ff5ac55aa)]
    fn rust_8a2ca52ff5ac55aa(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a2ca52ff5ac55aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a2ca52ff5ac55aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A2CA52FF5AC55AA,
        GROUP_NAME,
        "count_rust_application_w_w_json_8a2ca52ff5ac55aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a2ca52ff5ac55aa)]
    fn reference_8a2ca52ff5ac55aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a2ca52ff5ac55aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d76cb5181906fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D76CB5181906FA3,
        GROUP_NAME,
        "count_python_btree_hash_gist_gin_7d76cb5181906fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d76cb5181906fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d76cb5181906fa3)]
    fn native_7d76cb5181906fa3(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d76cb5181906fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d76cb5181906fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D76CB5181906FA3,
        GROUP_NAME,
        "count_rust_btree_hash_gist_gin_7d76cb5181906fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d76cb5181906fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d76cb5181906fa3)]
    fn rust_7d76cb5181906fa3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d76cb5181906fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d76cb5181906fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D76CB5181906FA3,
        GROUP_NAME,
        "count_rust_btree_hash_gist_gin_7d76cb5181906fa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d76cb5181906fa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d76cb5181906fa3)]
    fn reference_7d76cb5181906fa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d76cb5181906fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55684c8427a8e4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55684C8427A8E4AF,
        GROUP_NAME,
        "count_python_sun_mon_tue_wed_55684c8427a8e4af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::space_run(args = (8usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::alternating(args = (10usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55684c8427a8e4af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55684c8427a8e4af)]
    fn native_55684c8427a8e4af(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55684c8427a8e4af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55684c8427a8e4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55684C8427A8E4AF,
        GROUP_NAME,
        "count_rust_sun_mon_tue_wed_55684c8427a8e4af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55684c8427a8e4af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55684c8427a8e4af)]
    fn rust_55684c8427a8e4af(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55684c8427a8e4af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55684c8427a8e4af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55684C8427A8E4AF,
        GROUP_NAME,
        "count_rust_sun_mon_tue_wed_55684c8427a8e4af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55684c8427a8e4af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55684c8427a8e4af)]
    fn reference_55684c8427a8e4af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55684c8427a8e4af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9487b39d3d8a49e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9487B39D3D8A49E2,
        GROUP_NAME,
        "count_python_b_a_za_z_9487b39d3d8a49e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9487b39d3d8a49e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9487b39d3d8a49e2)]
    fn native_9487b39d3d8a49e2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9487b39d3d8a49e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9487b39d3d8a49e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9487B39D3D8A49E2,
        GROUP_NAME,
        "count_rust_b_a_za_z_9487b39d3d8a49e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9487b39d3d8a49e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9487b39d3d8a49e2)]
    fn rust_9487b39d3d8a49e2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9487b39d3d8a49e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9487b39d3d8a49e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9487B39D3D8A49E2,
        GROUP_NAME,
        "count_rust_b_a_za_z_9487b39d3d8a49e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9487b39d3d8a49e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9487b39d3d8a49e2)]
    fn reference_9487b39d3d8a49e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9487b39d3d8a49e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa65a1020487663e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA65A1020487663E,
        GROUP_NAME,
        "count_python_b_mbed_psa_a_fa65a1020487663e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa65a1020487663e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa65a1020487663e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa65a1020487663e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa65a1020487663e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa65a1020487663e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa65a1020487663e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa65a1020487663e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa65a1020487663e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa65a1020487663e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa65a1020487663e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa65a1020487663e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa65a1020487663e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa65a1020487663e)]
    fn native_fa65a1020487663e(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa65a1020487663e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa65a1020487663e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA65A1020487663E,
        GROUP_NAME,
        "count_rust_b_mbed_psa_a_fa65a1020487663e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa65a1020487663e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa65a1020487663e)]
    fn rust_fa65a1020487663e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa65a1020487663e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa65a1020487663e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA65A1020487663E,
        GROUP_NAME,
        "count_rust_b_mbed_psa_a_fa65a1020487663e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa65a1020487663e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa65a1020487663e)]
    fn reference_fa65a1020487663e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa65a1020487663e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27047acfbac8cd71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27047ACFBAC8CD71,
        GROUP_NAME,
        "count_python_b_bearer_basic_token_27047acfbac8cd71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::space_run(args = (8usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::alternating(args = (10usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27047acfbac8cd71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27047acfbac8cd71)]
    fn native_27047acfbac8cd71(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27047acfbac8cd71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27047acfbac8cd71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27047ACFBAC8CD71,
        GROUP_NAME,
        "count_rust_b_bearer_basic_token_27047acfbac8cd71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27047acfbac8cd71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27047acfbac8cd71)]
    fn rust_27047acfbac8cd71(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27047acfbac8cd71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27047acfbac8cd71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27047ACFBAC8CD71,
        GROUP_NAME,
        "count_rust_b_bearer_basic_token_27047acfbac8cd71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27047acfbac8cd71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27047acfbac8cd71)]
    fn reference_27047acfbac8cd71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27047acfbac8cd71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_846be3bc667a1b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_846BE3BC667A1B4D,
        GROUP_NAME,
        "count_python_bselected_int_real_kind_846be3bc667a1b4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_846be3bc667a1b4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_846be3bc667a1b4d)]
    fn native_846be3bc667a1b4d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_846be3bc667a1b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_846be3bc667a1b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_846BE3BC667A1B4D,
        GROUP_NAME,
        "count_rust_bselected_int_real_kind_846be3bc667a1b4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_846be3bc667a1b4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_846be3bc667a1b4d)]
    fn rust_846be3bc667a1b4d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_846be3bc667a1b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_846be3bc667a1b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_846BE3BC667A1B4D,
        GROUP_NAME,
        "count_rust_bselected_int_real_kind_846be3bc667a1b4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_846be3bc667a1b4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_846be3bc667a1b4d)]
    fn reference_846be3bc667a1b4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_846be3bc667a1b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a962e40380b02d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A962E40380B02D2,
        GROUP_NAME,
        "count_python_bbefore_this_w_existed_7a962e40380b02d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a962e40380b02d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a962e40380b02d2)]
    fn native_7a962e40380b02d2(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a962e40380b02d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a962e40380b02d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A962E40380B02D2,
        GROUP_NAME,
        "count_rust_bbefore_this_w_existed_7a962e40380b02d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a962e40380b02d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a962e40380b02d2)]
    fn rust_7a962e40380b02d2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a962e40380b02d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a962e40380b02d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A962E40380B02D2,
        GROUP_NAME,
        "count_rust_bbefore_this_w_existed_7a962e40380b02d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a962e40380b02d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a962e40380b02d2)]
    fn reference_7a962e40380b02d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a962e40380b02d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bc18186c92f7bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BC18186C92F7BBD,
        GROUP_NAME,
        "count_python_bnow_d_bcurrent_timestamp_2bc18186c92f7bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bc18186c92f7bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bc18186c92f7bbd)]
    fn native_2bc18186c92f7bbd(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bc18186c92f7bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bc18186c92f7bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BC18186C92F7BBD,
        GROUP_NAME,
        "count_rust_bnow_d_bcurrent_timestamp_2bc18186c92f7bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bc18186c92f7bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bc18186c92f7bbd)]
    fn rust_2bc18186c92f7bbd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bc18186c92f7bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bc18186c92f7bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BC18186C92F7BBD,
        GROUP_NAME,
        "count_rust_bnow_d_bcurrent_timestamp_2bc18186c92f7bbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bc18186c92f7bbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bc18186c92f7bbd)]
    fn reference_2bc18186c92f7bbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bc18186c92f7bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4932e1e1c1c192b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4932E1E1C1C192B3,
        GROUP_NAME,
        "count_python_bbegin_s_system_b_4932e1e1c1c192b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4932e1e1c1c192b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4932e1e1c1c192b3)]
    fn native_4932e1e1c1c192b3(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4932e1e1c1c192b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4932e1e1c1c192b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4932E1E1C1C192B3,
        GROUP_NAME,
        "count_rust_bbegin_s_system_b_4932e1e1c1c192b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4932e1e1c1c192b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4932e1e1c1c192b3)]
    fn rust_4932e1e1c1c192b3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4932e1e1c1c192b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4932e1e1c1c192b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4932E1E1C1C192B3,
        GROUP_NAME,
        "count_rust_bbegin_s_system_b_4932e1e1c1c192b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4932e1e1c1c192b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4932e1e1c1c192b3)]
    fn reference_4932e1e1c1c192b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4932e1e1c1c192b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73b3f16e8e22e4a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73B3F16E8E22E4A2,
        GROUP_NAME,
        "count_python_babstract_s_record_b_73b3f16e8e22e4a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73b3f16e8e22e4a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73b3f16e8e22e4a2)]
    fn native_73b3f16e8e22e4a2(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73b3f16e8e22e4a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73b3f16e8e22e4a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73B3F16E8E22E4A2,
        GROUP_NAME,
        "count_rust_babstract_s_record_b_73b3f16e8e22e4a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73b3f16e8e22e4a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73b3f16e8e22e4a2)]
    fn rust_73b3f16e8e22e4a2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73b3f16e8e22e4a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73b3f16e8e22e4a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73B3F16E8E22E4A2,
        GROUP_NAME,
        "count_rust_babstract_s_record_b_73b3f16e8e22e4a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73b3f16e8e22e4a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73b3f16e8e22e4a2)]
    fn reference_73b3f16e8e22e4a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73b3f16e8e22e4a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9477cd601d936ed6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9477CD601D936ED6,
        GROUP_NAME,
        "count_python_b_repository_repository_user_9477cd601d936ed6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::space_run(args = (8usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::alternating(args = (10usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9477cd601d936ed6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9477cd601d936ed6)]
    fn native_9477cd601d936ed6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9477cd601d936ed6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9477cd601d936ed6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9477CD601D936ED6,
        GROUP_NAME,
        "count_rust_b_repository_repository_user_9477cd601d936ed6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9477cd601d936ed6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9477cd601d936ed6)]
    fn rust_9477cd601d936ed6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9477cd601d936ed6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9477cd601d936ed6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9477CD601D936ED6,
        GROUP_NAME,
        "count_rust_b_repository_repository_user_9477cd601d936ed6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9477cd601d936ed6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9477cd601d936ed6)]
    fn reference_9477cd601d936ed6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9477cd601d936ed6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6558d9673f66aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6558D9673F66AA1,
        GROUP_NAME,
        "count_python_b_in_of_from_d6558d9673f66aa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6558d9673f66aa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6558d9673f66aa1)]
    fn native_d6558d9673f66aa1(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6558d9673f66aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6558d9673f66aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6558D9673F66AA1,
        GROUP_NAME,
        "count_rust_b_in_of_from_d6558d9673f66aa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6558d9673f66aa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6558d9673f66aa1)]
    fn rust_d6558d9673f66aa1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6558d9673f66aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6558d9673f66aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6558D9673F66AA1,
        GROUP_NAME,
        "count_rust_b_in_of_from_d6558d9673f66aa1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6558d9673f66aa1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6558d9673f66aa1)]
    fn reference_d6558d9673f66aa1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6558d9673f66aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_214ce288aca8bf46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_214CE288ACA8BF46,
        GROUP_NAME,
        "count_python_b_is_are_was_214ce288aca8bf46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::space_run(args = (8usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::alternating(args = (10usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_214ce288aca8bf46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_214ce288aca8bf46)]
    fn native_214ce288aca8bf46(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_214ce288aca8bf46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_214ce288aca8bf46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_214CE288ACA8BF46,
        GROUP_NAME,
        "count_rust_b_is_are_was_214ce288aca8bf46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_214ce288aca8bf46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_214ce288aca8bf46)]
    fn rust_214ce288aca8bf46(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_214ce288aca8bf46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_214ce288aca8bf46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_214CE288ACA8BF46,
        GROUP_NAME,
        "count_rust_b_is_are_was_214ce288aca8bf46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_214ce288aca8bf46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_214ce288aca8bf46)]
    fn reference_214ce288aca8bf46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_214ce288aca8bf46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbbb9d427682594f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBBB9D427682594F,
        GROUP_NAME,
        "count_python_s_s_o_ib_fbbb9d427682594f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbbb9d427682594f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbbb9d427682594f)]
    fn native_fbbb9d427682594f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbbb9d427682594f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbbb9d427682594f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBBB9D427682594F,
        GROUP_NAME,
        "count_rust_s_s_o_ib_fbbb9d427682594f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbbb9d427682594f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbbb9d427682594f)]
    fn rust_fbbb9d427682594f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbbb9d427682594f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbbb9d427682594f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBBB9D427682594F,
        GROUP_NAME,
        "count_rust_s_s_o_ib_fbbb9d427682594f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbbb9d427682594f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbbb9d427682594f)]
    fn reference_fbbb9d427682594f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbbb9d427682594f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5919b5efb0ff52dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5919B5EFB0FF52DC,
        GROUP_NAME,
        "count_python_t_n_t_s_5919b5efb0ff52dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5919b5efb0ff52dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5919b5efb0ff52dc)]
    fn native_5919b5efb0ff52dc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5919b5efb0ff52dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5919b5efb0ff52dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5919B5EFB0FF52DC,
        GROUP_NAME,
        "count_rust_t_n_t_s_5919b5efb0ff52dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5919b5efb0ff52dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5919b5efb0ff52dc)]
    fn rust_5919b5efb0ff52dc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5919b5efb0ff52dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5919b5efb0ff52dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5919B5EFB0FF52DC,
        GROUP_NAME,
        "count_rust_t_n_t_s_5919b5efb0ff52dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5919b5efb0ff52dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5919b5efb0ff52dc)]
    fn reference_5919b5efb0ff52dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5919b5efb0ff52dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5438d540cdfc5331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5438D540CDFC5331,
        GROUP_NAME,
        "count_python_ipy_ipynb_py_w_5438d540cdfc5331"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::space_run(args = (8usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::alternating(args = (10usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5438d540cdfc5331)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5438d540cdfc5331)]
    fn native_5438d540cdfc5331(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5438d540cdfc5331"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5438d540cdfc5331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5438D540CDFC5331,
        GROUP_NAME,
        "count_rust_ipy_ipynb_py_w_5438d540cdfc5331"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5438d540cdfc5331)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5438d540cdfc5331)]
    fn rust_5438d540cdfc5331(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5438d540cdfc5331"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5438d540cdfc5331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5438D540CDFC5331,
        GROUP_NAME,
        "count_rust_ipy_ipynb_py_w_5438d540cdfc5331"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5438d540cdfc5331)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5438d540cdfc5331)]
    fn reference_5438d540cdfc5331(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5438d540cdfc5331"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a1f3a6f588a3a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A1F3A6F588A3A7C,
        GROUP_NAME,
        "count_python_htm_html_1a1f3a6f588a3a7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a1f3a6f588a3a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a1f3a6f588a3a7c)]
    fn native_1a1f3a6f588a3a7c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a1f3a6f588a3a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a1f3a6f588a3a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A1F3A6F588A3A7C,
        GROUP_NAME,
        "count_rust_htm_html_1a1f3a6f588a3a7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a1f3a6f588a3a7c)]
    fn rust_1a1f3a6f588a3a7c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a1f3a6f588a3a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a1f3a6f588a3a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A1F3A6F588A3A7C,
        GROUP_NAME,
        "count_rust_htm_html_1a1f3a6f588a3a7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a1f3a6f588a3a7c)]
    fn reference_1a1f3a6f588a3a7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a1f3a6f588a3a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db82a26be1d06dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB82A26BE1D06DD1,
        GROUP_NAME,
        "count_rust_r_n_r_n_db82a26be1d06dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db82a26be1d06dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db82a26be1d06dd1)]
    fn rust_db82a26be1d06dd1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db82a26be1d06dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db82a26be1d06dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB82A26BE1D06DD1,
        GROUP_NAME,
        "count_rust_r_n_r_n_db82a26be1d06dd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db82a26be1d06dd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db82a26be1d06dd1)]
    fn reference_db82a26be1d06dd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db82a26be1d06dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a2c485ef99ee8db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A2C485EF99EE8DB,
        GROUP_NAME,
        "count_python_cherry_picked_from_commit_6a2c485ef99ee8db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a2c485ef99ee8db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a2c485ef99ee8db)]
    fn native_6a2c485ef99ee8db(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a2c485ef99ee8db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a2c485ef99ee8db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A2C485EF99EE8DB,
        GROUP_NAME,
        "count_rust_cherry_picked_from_commit_6a2c485ef99ee8db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a2c485ef99ee8db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a2c485ef99ee8db)]
    fn rust_6a2c485ef99ee8db(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a2c485ef99ee8db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a2c485ef99ee8db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A2C485EF99EE8DB,
        GROUP_NAME,
        "count_rust_cherry_picked_from_commit_6a2c485ef99ee8db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a2c485ef99ee8db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a2c485ef99ee8db)]
    fn reference_6a2c485ef99ee8db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a2c485ef99ee8db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f8cd3e0dd6db1b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F8CD3E0DD6DB1B3,
        GROUP_NAME,
        "count_python_p_path_ansible_collections_6f8cd3e0dd6db1b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f8cd3e0dd6db1b3)]
    fn native_6f8cd3e0dd6db1b3(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f8cd3e0dd6db1b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f8cd3e0dd6db1b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F8CD3E0DD6DB1B3,
        GROUP_NAME,
        "count_rust_p_path_ansible_collections_6f8cd3e0dd6db1b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f8cd3e0dd6db1b3)]
    fn rust_6f8cd3e0dd6db1b3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f8cd3e0dd6db1b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f8cd3e0dd6db1b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F8CD3E0DD6DB1B3,
        GROUP_NAME,
        "count_rust_p_path_ansible_collections_6f8cd3e0dd6db1b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f8cd3e0dd6db1b3)]
    fn reference_6f8cd3e0dd6db1b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f8cd3e0dd6db1b3"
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
                criterion::BenchmarkId::new(RUST_66E554CC694F76B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66e554cc694f76b6(regime);
                    bencher.iter(|| rust_66e554cc694f76b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66E554CC694F76B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66e554cc694f76b6(regime);
                    bencher.iter(|| reference_66e554cc694f76b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_878988A38A83B37D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_878988a38a83b37d(regime);
                    bencher.iter(|| rust_878988a38a83b37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_878988A38A83B37D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_878988a38a83b37d(regime);
                    bencher.iter(|| reference_878988a38a83b37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C66994ADC5A995FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c66994adc5a995fa(regime);
                    bencher.iter(|| native_c66994adc5a995fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C66994ADC5A995FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c66994adc5a995fa(regime);
                    bencher.iter(|| rust_c66994adc5a995fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C66994ADC5A995FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c66994adc5a995fa(regime);
                    bencher.iter(|| reference_c66994adc5a995fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D97963FBC66FDE99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d97963fbc66fde99(regime);
                    bencher.iter(|| native_d97963fbc66fde99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D97963FBC66FDE99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d97963fbc66fde99(regime);
                    bencher.iter(|| rust_d97963fbc66fde99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D97963FBC66FDE99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d97963fbc66fde99(regime);
                    bencher.iter(|| reference_d97963fbc66fde99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5C3108674BDE10D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5c3108674bde10d(regime);
                    bencher.iter(|| native_f5c3108674bde10d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5C3108674BDE10D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5c3108674bde10d(regime);
                    bencher.iter(|| rust_f5c3108674bde10d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5C3108674BDE10D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5c3108674bde10d(regime);
                    bencher.iter(|| reference_f5c3108674bde10d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0557CD1B679AF00B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0557cd1b679af00b(regime);
                    bencher.iter(|| native_0557cd1b679af00b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0557CD1B679AF00B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0557cd1b679af00b(regime);
                    bencher.iter(|| rust_0557cd1b679af00b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0557CD1B679AF00B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0557cd1b679af00b(regime);
                    bencher.iter(|| reference_0557cd1b679af00b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B75E745722917A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b75e745722917a6(regime);
                    bencher.iter(|| native_7b75e745722917a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B75E745722917A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b75e745722917a6(regime);
                    bencher.iter(|| rust_7b75e745722917a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B75E745722917A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b75e745722917a6(regime);
                    bencher.iter(|| reference_7b75e745722917a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA28BDD1727C6341.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa28bdd1727c6341(regime);
                    bencher.iter(|| native_aa28bdd1727c6341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA28BDD1727C6341.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa28bdd1727c6341(regime);
                    bencher.iter(|| rust_aa28bdd1727c6341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA28BDD1727C6341.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa28bdd1727c6341(regime);
                    bencher.iter(|| reference_aa28bdd1727c6341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A31A128D85B5ADA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a31a128d85b5ada9(regime);
                    bencher.iter(|| native_a31a128d85b5ada9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A31A128D85B5ADA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a31a128d85b5ada9(regime);
                    bencher.iter(|| rust_a31a128d85b5ada9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A31A128D85B5ADA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a31a128d85b5ada9(regime);
                    bencher.iter(|| reference_a31a128d85b5ada9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21611377DFE4A57E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21611377dfe4a57e(regime);
                    bencher.iter(|| rust_21611377dfe4a57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21611377DFE4A57E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21611377dfe4a57e(regime);
                    bencher.iter(|| reference_21611377dfe4a57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3088F2F34691AD15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3088f2f34691ad15(regime);
                    bencher.iter(|| native_3088f2f34691ad15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3088F2F34691AD15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3088f2f34691ad15(regime);
                    bencher.iter(|| rust_3088f2f34691ad15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3088F2F34691AD15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3088f2f34691ad15(regime);
                    bencher.iter(|| reference_3088f2f34691ad15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A2CA52FF5AC55AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a2ca52ff5ac55aa(regime);
                    bencher.iter(|| native_8a2ca52ff5ac55aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A2CA52FF5AC55AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a2ca52ff5ac55aa(regime);
                    bencher.iter(|| rust_8a2ca52ff5ac55aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A2CA52FF5AC55AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a2ca52ff5ac55aa(regime);
                    bencher.iter(|| reference_8a2ca52ff5ac55aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D76CB5181906FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d76cb5181906fa3(regime);
                    bencher.iter(|| native_7d76cb5181906fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D76CB5181906FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d76cb5181906fa3(regime);
                    bencher.iter(|| rust_7d76cb5181906fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D76CB5181906FA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d76cb5181906fa3(regime);
                    bencher.iter(|| reference_7d76cb5181906fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55684C8427A8E4AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55684c8427a8e4af(regime);
                    bencher.iter(|| native_55684c8427a8e4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55684C8427A8E4AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55684c8427a8e4af(regime);
                    bencher.iter(|| rust_55684c8427a8e4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55684C8427A8E4AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55684c8427a8e4af(regime);
                    bencher.iter(|| reference_55684c8427a8e4af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9487B39D3D8A49E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9487b39d3d8a49e2(regime);
                    bencher.iter(|| native_9487b39d3d8a49e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9487B39D3D8A49E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9487b39d3d8a49e2(regime);
                    bencher.iter(|| rust_9487b39d3d8a49e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9487B39D3D8A49E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9487b39d3d8a49e2(regime);
                    bencher.iter(|| reference_9487b39d3d8a49e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA65A1020487663E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa65a1020487663e(regime);
                    bencher.iter(|| native_fa65a1020487663e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA65A1020487663E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa65a1020487663e(regime);
                    bencher.iter(|| rust_fa65a1020487663e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA65A1020487663E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa65a1020487663e(regime);
                    bencher.iter(|| reference_fa65a1020487663e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27047ACFBAC8CD71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27047acfbac8cd71(regime);
                    bencher.iter(|| native_27047acfbac8cd71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27047ACFBAC8CD71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27047acfbac8cd71(regime);
                    bencher.iter(|| rust_27047acfbac8cd71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27047ACFBAC8CD71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27047acfbac8cd71(regime);
                    bencher.iter(|| reference_27047acfbac8cd71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_846BE3BC667A1B4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_846be3bc667a1b4d(regime);
                    bencher.iter(|| native_846be3bc667a1b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_846BE3BC667A1B4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_846be3bc667a1b4d(regime);
                    bencher.iter(|| rust_846be3bc667a1b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_846BE3BC667A1B4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_846be3bc667a1b4d(regime);
                    bencher.iter(|| reference_846be3bc667a1b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A962E40380B02D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a962e40380b02d2(regime);
                    bencher.iter(|| native_7a962e40380b02d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A962E40380B02D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a962e40380b02d2(regime);
                    bencher.iter(|| rust_7a962e40380b02d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A962E40380B02D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a962e40380b02d2(regime);
                    bencher.iter(|| reference_7a962e40380b02d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BC18186C92F7BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bc18186c92f7bbd(regime);
                    bencher.iter(|| native_2bc18186c92f7bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BC18186C92F7BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bc18186c92f7bbd(regime);
                    bencher.iter(|| rust_2bc18186c92f7bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BC18186C92F7BBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bc18186c92f7bbd(regime);
                    bencher.iter(|| reference_2bc18186c92f7bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4932E1E1C1C192B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4932e1e1c1c192b3(regime);
                    bencher.iter(|| native_4932e1e1c1c192b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4932E1E1C1C192B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4932e1e1c1c192b3(regime);
                    bencher.iter(|| rust_4932e1e1c1c192b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4932E1E1C1C192B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4932e1e1c1c192b3(regime);
                    bencher.iter(|| reference_4932e1e1c1c192b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73B3F16E8E22E4A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73b3f16e8e22e4a2(regime);
                    bencher.iter(|| native_73b3f16e8e22e4a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73B3F16E8E22E4A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73b3f16e8e22e4a2(regime);
                    bencher.iter(|| rust_73b3f16e8e22e4a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73B3F16E8E22E4A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73b3f16e8e22e4a2(regime);
                    bencher.iter(|| reference_73b3f16e8e22e4a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9477CD601D936ED6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9477cd601d936ed6(regime);
                    bencher.iter(|| native_9477cd601d936ed6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9477CD601D936ED6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9477cd601d936ed6(regime);
                    bencher.iter(|| rust_9477cd601d936ed6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9477CD601D936ED6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9477cd601d936ed6(regime);
                    bencher.iter(|| reference_9477cd601d936ed6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6558D9673F66AA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6558d9673f66aa1(regime);
                    bencher.iter(|| native_d6558d9673f66aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6558D9673F66AA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6558d9673f66aa1(regime);
                    bencher.iter(|| rust_d6558d9673f66aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6558D9673F66AA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6558d9673f66aa1(regime);
                    bencher.iter(|| reference_d6558d9673f66aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_214CE288ACA8BF46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_214ce288aca8bf46(regime);
                    bencher.iter(|| native_214ce288aca8bf46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_214CE288ACA8BF46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_214ce288aca8bf46(regime);
                    bencher.iter(|| rust_214ce288aca8bf46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_214CE288ACA8BF46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_214ce288aca8bf46(regime);
                    bencher.iter(|| reference_214ce288aca8bf46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBBB9D427682594F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbbb9d427682594f(regime);
                    bencher.iter(|| native_fbbb9d427682594f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBBB9D427682594F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbbb9d427682594f(regime);
                    bencher.iter(|| rust_fbbb9d427682594f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBBB9D427682594F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbbb9d427682594f(regime);
                    bencher.iter(|| reference_fbbb9d427682594f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5919B5EFB0FF52DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5919b5efb0ff52dc(regime);
                    bencher.iter(|| native_5919b5efb0ff52dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5919B5EFB0FF52DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5919b5efb0ff52dc(regime);
                    bencher.iter(|| rust_5919b5efb0ff52dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5919B5EFB0FF52DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5919b5efb0ff52dc(regime);
                    bencher.iter(|| reference_5919b5efb0ff52dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5438D540CDFC5331.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5438d540cdfc5331(regime);
                    bencher.iter(|| native_5438d540cdfc5331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5438D540CDFC5331.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5438d540cdfc5331(regime);
                    bencher.iter(|| rust_5438d540cdfc5331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5438D540CDFC5331.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5438d540cdfc5331(regime);
                    bencher.iter(|| reference_5438d540cdfc5331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A1F3A6F588A3A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a1f3a6f588a3a7c(regime);
                    bencher.iter(|| native_1a1f3a6f588a3a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A1F3A6F588A3A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a1f3a6f588a3a7c(regime);
                    bencher.iter(|| rust_1a1f3a6f588a3a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A1F3A6F588A3A7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a1f3a6f588a3a7c(regime);
                    bencher.iter(|| reference_1a1f3a6f588a3a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB82A26BE1D06DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db82a26be1d06dd1(regime);
                    bencher.iter(|| rust_db82a26be1d06dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB82A26BE1D06DD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db82a26be1d06dd1(regime);
                    bencher.iter(|| reference_db82a26be1d06dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A2C485EF99EE8DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a2c485ef99ee8db(regime);
                    bencher.iter(|| native_6a2c485ef99ee8db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A2C485EF99EE8DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a2c485ef99ee8db(regime);
                    bencher.iter(|| rust_6a2c485ef99ee8db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A2C485EF99EE8DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a2c485ef99ee8db(regime);
                    bencher.iter(|| reference_6a2c485ef99ee8db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F8CD3E0DD6DB1B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f8cd3e0dd6db1b3(regime);
                    bencher.iter(|| native_6f8cd3e0dd6db1b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F8CD3E0DD6DB1B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f8cd3e0dd6db1b3(regime);
                    bencher.iter(|| rust_6f8cd3e0dd6db1b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F8CD3E0DD6DB1B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f8cd3e0dd6db1b3(regime);
                    bencher.iter(|| reference_6f8cd3e0dd6db1b3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_66E554CC694F76B6 , REFERENCE_66E554CC694F76B6 , RUST_878988A38A83B37D , REFERENCE_878988A38A83B37D , NATIVE_C66994ADC5A995FA , RUST_C66994ADC5A995FA , REFERENCE_C66994ADC5A995FA , NATIVE_D97963FBC66FDE99 , RUST_D97963FBC66FDE99 , REFERENCE_D97963FBC66FDE99 , NATIVE_F5C3108674BDE10D , RUST_F5C3108674BDE10D , REFERENCE_F5C3108674BDE10D , NATIVE_0557CD1B679AF00B , RUST_0557CD1B679AF00B , REFERENCE_0557CD1B679AF00B , NATIVE_7B75E745722917A6 , RUST_7B75E745722917A6 , REFERENCE_7B75E745722917A6 , NATIVE_AA28BDD1727C6341 , RUST_AA28BDD1727C6341 , REFERENCE_AA28BDD1727C6341 , NATIVE_A31A128D85B5ADA9 , RUST_A31A128D85B5ADA9 , REFERENCE_A31A128D85B5ADA9 , RUST_21611377DFE4A57E , REFERENCE_21611377DFE4A57E , NATIVE_3088F2F34691AD15 , RUST_3088F2F34691AD15 , REFERENCE_3088F2F34691AD15 , NATIVE_8A2CA52FF5AC55AA , RUST_8A2CA52FF5AC55AA , REFERENCE_8A2CA52FF5AC55AA , NATIVE_7D76CB5181906FA3 , RUST_7D76CB5181906FA3 , REFERENCE_7D76CB5181906FA3 , NATIVE_55684C8427A8E4AF , RUST_55684C8427A8E4AF , REFERENCE_55684C8427A8E4AF , NATIVE_9487B39D3D8A49E2 , RUST_9487B39D3D8A49E2 , REFERENCE_9487B39D3D8A49E2 , NATIVE_FA65A1020487663E , RUST_FA65A1020487663E , REFERENCE_FA65A1020487663E , NATIVE_27047ACFBAC8CD71 , RUST_27047ACFBAC8CD71 , REFERENCE_27047ACFBAC8CD71 , NATIVE_846BE3BC667A1B4D , RUST_846BE3BC667A1B4D , REFERENCE_846BE3BC667A1B4D , NATIVE_7A962E40380B02D2 , RUST_7A962E40380B02D2 , REFERENCE_7A962E40380B02D2 , NATIVE_2BC18186C92F7BBD , RUST_2BC18186C92F7BBD , REFERENCE_2BC18186C92F7BBD , NATIVE_4932E1E1C1C192B3 , RUST_4932E1E1C1C192B3 , REFERENCE_4932E1E1C1C192B3 , NATIVE_73B3F16E8E22E4A2 , RUST_73B3F16E8E22E4A2 , REFERENCE_73B3F16E8E22E4A2 , NATIVE_9477CD601D936ED6 , RUST_9477CD601D936ED6 , REFERENCE_9477CD601D936ED6 , NATIVE_D6558D9673F66AA1 , RUST_D6558D9673F66AA1 , REFERENCE_D6558D9673F66AA1 , NATIVE_214CE288ACA8BF46 , RUST_214CE288ACA8BF46 , REFERENCE_214CE288ACA8BF46 , NATIVE_FBBB9D427682594F , RUST_FBBB9D427682594F , REFERENCE_FBBB9D427682594F , NATIVE_5919B5EFB0FF52DC , RUST_5919B5EFB0FF52DC , REFERENCE_5919B5EFB0FF52DC , NATIVE_5438D540CDFC5331 , RUST_5438D540CDFC5331 , REFERENCE_5438D540CDFC5331 , NATIVE_1A1F3A6F588A3A7C , RUST_1A1F3A6F588A3A7C , REFERENCE_1A1F3A6F588A3A7C , RUST_DB82A26BE1D06DD1 , REFERENCE_DB82A26BE1D06DD1 , NATIVE_6A2C485EF99EE8DB , RUST_6A2C485EF99EE8DB , REFERENCE_6A2C485EF99EE8DB , NATIVE_6F8CD3E0DD6DB1B3 , RUST_6F8CD3E0DD6DB1B3 , REFERENCE_6F8CD3E0DD6DB1B3] , } , } ,);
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
