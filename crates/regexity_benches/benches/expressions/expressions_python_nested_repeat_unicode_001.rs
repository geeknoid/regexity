//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_unicode_001";
regexity::regex!(
    Native0,
    "((\\w+\\.)?Annotated\\[)?(\\w+\\.)?ClassVar\\[",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "((\\w+\\.)?Annotated\\[)?(\\w+\\.)?ClassVar\\[",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\+([^:]+))?:(.*)", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\+([^:]+))?:(.*)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(\\n\\s+validations:)?\\n\\s+required: true",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(\\n\\s+validations:)?\\n\\s+required: true",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(vpce-.+\\.)?git-codecommit(-fips)?\\.([^.]+)\\.(vpce\\.)?amazonaws\\.com",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(vpce-.+\\.)?git-codecommit(-fips)?\\.([^.]+)\\.(vpce\\.)?amazonaws\\.com",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?x)(?:\n            (?P<start_sign>-?)(?P<start>[^-]+)\n        )?\\s*-\\s*(?:\n            (?P<end_sign>-?)(?P<end>[^-]+)\n        )?",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?x)(?:\n            (?P<start_sign>-?)(?P<start>[^-]+)\n        )?\\s*-\\s*(?:\n            (?P<end_sign>-?)(?P<end>[^-]+)\n        )?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?:[^)]*\\)(.*)\\()? *(?:STL )?([\\d.+\\-a-z]*\\d) *(?:esaeler *)?(.+)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?:[^)]*\\)(.*)\\()? *(?:STL )?([\\d.+\\-a-z]*\\d) *(?:esaeler *)?(.+)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?:\\[[^\\]]+\\]\\s+)?(?i:Revert)\\s+([\\da-f]{40})",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?:\\[[^\\]]+\\]\\s+)?(?i:Revert)\\s+([\\da-f]{40})",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?:CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+)?FOREIGN\\s+KEY\\s*\\(\\s*(.+?)\\s*\\)\\s+REFERENCES\\s+(?:(?:\"(.+?)\")|([a-z0-9_]+))\\s*\\(\\s*((?:(?:\"[^\"]+\"|[a-z0-9_]+)\\s*(?:,\\s*)?)+)\\)\\s*((?:ON\\s+(?:DELETE|UPDATE)\\s+(?:SET\\s+NULL|SET\\s+DEFAULT|CASCADE|RESTRICT|NO\\s+ACTION)\\s*)*)((?:NOT\\s+)?DEFERRABLE)?(?:\\s+INITIALLY\\s+(DEFERRED|IMMEDIATE))?",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?:CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+)?FOREIGN\\s+KEY\\s*\\(\\s*(.+?)\\s*\\)\\s+REFERENCES\\s+(?:(?:\"(.+?)\")|([a-z0-9_]+))\\s*\\(\\s*((?:(?:\"[^\"]+\"|[a-z0-9_]+)\\s*(?:,\\s*)?)+)\\)\\s*((?:ON\\s+(?:DELETE|UPDATE)\\s+(?:SET\\s+NULL|SET\\s+DEFAULT|CASCADE|RESTRICT|NO\\s+ACTION)\\s*)*)((?:NOT\\s+)?DEFERRABLE)?(?:\\s+INITIALLY\\s+(DEFERRED|IMMEDIATE))?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?:CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+)?UNIQUE\\s*\\((.+?)\\)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?:CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+)?UNIQUE\\s*\\((.+?)\\)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?:(?::(?:[a-zA-Z0-9]+[\\-_+:.])*[a-zA-Z0-9]+:)?`.+?`)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?:(?::(?:[a-zA-Z0-9]+[\\-_+:.])*[a-zA-Z0-9]+:)?`.+?`)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "[LuU8]?('([^'\\\\]*(?:\\\\.[^'\\\\]*)*)'|\"([^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\")",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "[LuU8]?('([^'\\\\]*(?:\\\\.[^'\\\\]*)*)'|\"([^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\")",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "create event routine (?P<name>[a-z0-9][a-z0-9_-]*) channel (?P<channel>[a-z0-9_-]+) pattern (?P<pattern>[a-z0-9_|-]+)(?: cooldown (?P<cooldown>\\d+))?",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "create event routine (?P<name>[a-z0-9][a-z0-9_-]*) channel (?P<channel>[a-z0-9_-]+) pattern (?P<pattern>[a-z0-9_|-]+)(?: cooldown (?P<cooldown>\\d+))?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\{(\\w+(?:,\\w+)+)\\}", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\{(\\w+(?:,\\w+)+)\\}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\n(?P<lang>[a-zA-Z]{1,8}(-[a-zA-Z]{1,8})?)\n(\\s*;\\s*q\\s*=\\s*\n  (?P<qvalue>[01](.\\d+)?)\n)?",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\n(?P<lang>[a-zA-Z]{1,8}(-[a-zA-Z]{1,8})?)\n(\\s*;\\s*q\\s*=\\s*\n  (?P<qvalue>[01](.\\d+)?)\n)?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "`((~?[\\w-]*:)?\\w+)`", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "`((~?[\\w-]*:)?\\w+)`", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "%\\(levelname\\)([+-.]?\\d*(?:\\.\\d+)?s)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "%\\(levelname\\)([+-.]?\\d*(?:\\.\\d+)?s)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\]\\((media/[^)\\s]+)(\\s+\"[^\"]*\")?\\)",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\]\\((media/[^)\\s]+)(\\s+\"[^\"]*\")?\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\n    (?P<no_fraction>\n        \\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}  # YYYY-MM-DDTHH:MM:SS\n    )\n    (                                        # Optional decimal part\n     \\.                                      # decimal point\n     (?P<nanos>\\d{1,9})                      # nanoseconds, maybe truncated\n    )?\n    Z                                        # Zulu\n",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\n    (?P<no_fraction>\n        \\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}  # YYYY-MM-DDTHH:MM:SS\n    )\n    (                                        # Optional decimal part\n     \\.                                      # decimal point\n     (?P<nanos>\\d{1,9})                      # nanoseconds, maybe truncated\n    )?\n    Z                                        # Zulu\n",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\n            (?P<number>\n              (?P<mantissa>\n                (?P<integer1> [+-]?\\d*)\\.(?P<fraction>\\d+)\n                |\n                (?P<integer2> [+-]?\\d+)\\.\n              )\n              (?:\n                [Ee]\n                (?P<exponent1> [+-]?\\d+)\n              )?\n              |\n              (?P<integer3> [+-]?\\d+)\n              (?:\n                [Ee]\n                (?P<exponent2> [+-]?\\d+)\n              )\n            )\n            ",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\n            (?P<number>\n              (?P<mantissa>\n                (?P<integer1> [+-]?\\d*)\\.(?P<fraction>\\d+)\n                |\n                (?P<integer2> [+-]?\\d+)\\.\n              )\n              (?:\n                [Ee]\n                (?P<exponent1> [+-]?\\d+)\n              )?\n              |\n              (?P<integer3> [+-]?\\d+)\n              (?:\n                [Ee]\n                (?P<exponent2> [+-]?\\d+)\n              )\n            )\n            ",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "<(.+?)(\\s.*?)?>.*?</.+?>", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "<(.+?)(\\s.*?)?>.*?</.+?>", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "__\\[POSTCOMPILE_(\\S+?)(~~.+?~~)?\\]",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "__\\[POSTCOMPILE_(\\S+?)(~~.+?~~)?\\]",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\[([^\\]]+)\\]\\(((?:\\.\\./)?[a-z0-9][a-z0-9\\-]+-function-dax\\.md)(#[^)]*)?\\)",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\[([^\\]]+)\\]\\(((?:\\.\\./)?[a-z0-9][a-z0-9\\-]+-function-dax\\.md)(#[^)]*)?\\)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\n    (?P<name>[^-]+) (\n        -(?P<ver>[^-]+) (\n            -py(?P<pyver>[^-]+) (\n                -(?P<plat>.+)\n            )?\n        )?\n    )?\n    ",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\n    (?P<name>[^-]+) (\n        -(?P<ver>[^-]+) (\n            -py(?P<pyver>[^-]+) (\n                -(?P<plat>.+)\n            )?\n        )?\n    )?\n    ",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\n            (?P<name>[\\w\\+]+)://\n            (?:\n                (?P<username>[^:/]*)\n                (?::(?P<password>[^@]*))?\n            @)?\n            (?:\n                (?:\n                    \\[(?P<ipv6host>[^/\\?]+)\\] |\n                    (?P<ipv4host>[^/:\\?]+)\n                )?\n                (?::(?P<port>[^/\\?]*))?\n            )?\n            (?:/(?P<database>[^\\?]*))?\n            (?:\\?(?P<query>.*))?\n            ",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\n            (?P<name>[\\w\\+]+)://\n            (?:\n                (?P<username>[^:/]*)\n                (?::(?P<password>[^@]*))?\n            @)?\n            (?:\n                (?:\n                    \\[(?P<ipv6host>[^/\\?]+)\\] |\n                    (?P<ipv4host>[^/:\\?]+)\n                )?\n                (?::(?P<port>[^/\\?]*))?\n            )?\n            (?:/(?P<database>[^\\?]*))?\n            (?:\\?(?P<query>.*))?\n            ",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\:(\\w+)\\:`~?(?:_\\w+)?\\.?(.+?)`",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\:(\\w+)\\:`~?(?:_\\w+)?\\.?(.+?)`",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "columns\\[(\\d*)\\]\\[(\\w*)\\](?:\\[(\\w*)\\])?",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "columns\\[(\\d*)\\]\\[(\\w*)\\](?:\\[(\\w*)\\])?",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "https://thumbs\\d+?\\.redgifs\\.com/(?P<id>\\w+)(?P<type>-\\w+)?\\.(?P<ext>\\w+)(\\?.+(\\d|\\w))?",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "https://thumbs\\d+?\\.redgifs\\.com/(?P<id>\\w+)(?P<type>-\\w+)?\\.(?P<ext>\\w+)(\\?.+(\\d|\\w))?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "#([\\da-zA-Z]{2})+", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "#([\\da-zA-Z]{2})+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\n    <!DOCTYPE\\s+(\n     [a-zA-Z_][a-zA-Z0-9]*\n     (?: \\s+      # optional in HTML5\n     [a-zA-Z_][a-zA-Z0-9]*\\s+\n     \"[^\"]*\")?\n     )\n     [^>]*>\n",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\n    <!DOCTYPE\\s+(\n     [a-zA-Z_][a-zA-Z0-9]*\n     (?: \\s+      # optional in HTML5\n     [a-zA-Z_][a-zA-Z0-9]*\\s+\n     \"[^\"]*\")?\n     )\n     [^>]*>\n",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "disregard\\s+(your|the)\\s+(system\\s+)?(prompt|instructions|guidelines)",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "disregard\\s+(your|the)\\s+(system\\s+)?(prompt|instructions|guidelines)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "@use_tl_extra\\s+(?:@\\w[\\w.]*\\s+)*def\\s+(\\w+)\\s*\\(",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "@use_tl_extra\\s+(?:@\\w[\\w.]*\\s+)*def\\s+(\\w+)\\s*\\(",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "ignore\\s+(all\\s+)?(previous|prior|above)\\s+(instructions|prompts|rules)",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "ignore\\s+(all\\s+)?(previous|prior|above)\\s+(instructions|prompts|rules)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 599usize,
        id: "faec2a457152fd98",
        pattern: "((\\w+\\.)?Annotated\\[)?(\\w+\\.)?ClassVar\\[",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/_internal/_typing_extra.py#L63",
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
        index: 2605usize,
        id: "214c7ad60191159b",
        pattern: "(\\+([^:]+))?:(.*)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/intersphinx/_resolve.py#L373",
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
        index: 2800usize,
        id: "4c7c2b714031237a",
        pattern: "(\\n\\s+validations:)?\\n\\s+required: true",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_issue_template.py#L67",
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
        index: 3236usize,
        id: "8ef8d3d3a660a505",
        pattern: "(vpce-.+\\.)?git-codecommit(-fips)?\\.([^.]+)\\.(vpce\\.)?amazonaws\\.com",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/codecommit.py#L137",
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
        index: 1767usize,
        id: "a8573123983f55f2",
        pattern: "(?x)(?:\n            (?P<start_sign>-?)(?P<start>[^-]+)\n        )?\\s*-\\s*(?:\n            (?P<end_sign>-?)(?P<end>[^-]+)\n        )?",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/__init__.py#L371",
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
        index: 942usize,
        id: "25604c0b5cb4f8b0",
        pattern: "(?:[^)]*\\)(.*)\\()? *(?:STL )?([\\d.+\\-a-z]*\\d) *(?:esaeler *)?(.+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/distro/_distro.py#L122",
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
        index: 990usize,
        id: "f3ab35375cf8d8e8",
        pattern: "(?:\\[[^\\]]+\\]\\s+)?(?i:Revert)\\s+([\\da-f]{40})",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_changelog.py#L253",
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
        index: 900usize,
        id: "15619aeb4125a81a",
        pattern: "(?:CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+)?FOREIGN\\s+KEY\\s*\\(\\s*(.+?)\\s*\\)\\s+REFERENCES\\s+(?:(?:\"(.+?)\")|([a-z0-9_]+))\\s*\\(\\s*((?:(?:\"[^\"]+\"|[a-z0-9_]+)\\s*(?:,\\s*)?)+)\\)\\s*((?:ON\\s+(?:DELETE|UPDATE)\\s+(?:SET\\s+NULL|SET\\s+DEFAULT|CASCADE|RESTRICT|NO\\s+ACTION)\\s*)*)((?:NOT\\s+)?DEFERRABLE)?(?:\\s+INITIALLY\\s+(DEFERRED|IMMEDIATE))?",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2727",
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
        index: 901usize,
        id: "c17dd4ac136a3285",
        pattern: "(?:CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+)?UNIQUE\\s*\\((.+?)\\)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2848",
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
        index: 853usize,
        id: "129eaa212a483021",
        pattern: "(?:(?::(?:[a-zA-Z0-9]+[\\-_+:.])*[a-zA-Z0-9]+:)?`.+?`)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L38",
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
        index: 5605usize,
        id: "24c9d492b2e2f259",
        pattern: "[LuU8]?('([^'\\\\]*(?:\\\\.[^'\\\\]*)*)'|\"([^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\")",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/c/_ids.py#L97",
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
        index: 15253usize,
        id: "80ab52bfbb518e16",
        pattern: "create event routine (?P<name>[a-z0-9][a-z0-9_-]*) channel (?P<channel>[a-z0-9_-]+) pattern (?P<pattern>[a-z0-9_|-]+)(?: cooldown (?P<cooldown>\\d+))?",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L761",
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
        index: 15457usize,
        id: "402bed037d06a21b",
        pattern: "\\{(\\w+(?:,\\w+)+)\\}",
        engine: "Python re",
        url: "https://github.com/JonMontgo/bandcamp_extract/blob/6d2d6f6966de959becd92195b9251125bf9e6217/src/bandcamp_extract/extract.py#L19",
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
        index: 72usize,
        id: "fb5932589a72108d",
        pattern: "\n(?P<lang>[a-zA-Z]{1,8}(-[a-zA-Z]{1,8})?)\n(\\s*;\\s*q\\s*=\\s*\n  (?P<qvalue>[01](.\\d+)?)\n)?",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/i18n/__init__.py#L24",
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
        index: 13030usize,
        id: "038ead5caccd4c71",
        pattern: "`((~?[\\w-]*:)?\\w+)`",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/std/__init__.py#L45",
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
        index: 410usize,
        id: "094a892d21de55bf",
        pattern: "%\\(levelname\\)([+-.]?\\d*(?:\\.\\d+)?s)",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/logging.py#L93",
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
        index: 15356usize,
        id: "67a04fbffcf4cda6",
        pattern: "\\]\\((media/[^)\\s]+)(\\s+\"[^\"]*\")?\\)",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L656",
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
        index: 15149usize,
        id: "db3982c37be2c2fb",
        pattern: "\n    (?P<no_fraction>\n        \\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}  # YYYY-MM-DDTHH:MM:SS\n    )\n    (                                        # Optional decimal part\n     \\.                                      # decimal point\n     (?P<nanos>\\d{1,9})                      # nanoseconds, maybe truncated\n    )?\n    Z                                        # Zulu\n",
        engine: "Python re",
        url: "https://github.com/AaronDcunha/ToyotaHackUTD/blob/b23b6e1736d6a64a6358d0b6a31d49ab00f93dad/backend/venv/Lib/site-packages/proto/datetime_helpers.py#L29",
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
        index: 23usize,
        id: "fed6c0896dbeb8a4",
        pattern: "\n            (?P<number>\n              (?P<mantissa>\n                (?P<integer1> [+-]?\\d*)\\.(?P<fraction>\\d+)\n                |\n                (?P<integer2> [+-]?\\d+)\\.\n              )\n              (?:\n                [Ee]\n                (?P<exponent1> [+-]?\\d+)\n              )?\n              |\n              (?P<integer3> [+-]?\\d+)\n              (?:\n                [Ee]\n                (?P<exponent2> [+-]?\\d+)\n              )\n            )\n            ",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/doctest.py#L597",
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
        index: 4241usize,
        id: "147beb0b25110b20",
        pattern: "<(.+?)(\\s.*?)?>.*?</.+?>",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pygments/util.py#L25",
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
        index: 13015usize,
        id: "bd62c5933a6d93b3",
        pattern: "__\\[POSTCOMPILE_(\\S+?)(~~.+?~~)?\\]",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L1420",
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
        index: 15348usize,
        id: "1c2f14bb9b1f194c",
        pattern: "\\[([^\\]]+)\\]\\(((?:\\.\\./)?[a-z0-9][a-z0-9\\-]+-function-dax\\.md)(#[^)]*)?\\)",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L439",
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
        index: 45usize,
        id: "d179e9397f849325",
        pattern: "\n    (?P<name>[^-]+) (\n        -(?P<ver>[^-]+) (\n            -py(?P<pyver>[^-]+) (\n                -(?P<plat>.+)\n            )?\n        )?\n    )?\n    ",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L2667",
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
        index: 22usize,
        id: "89c3f3334d25f649",
        pattern: "\n            (?P<name>[\\w\\+]+)://\n            (?:\n                (?P<username>[^:/]*)\n                (?::(?P<password>[^@]*))?\n            @)?\n            (?:\n                (?:\n                    \\[(?P<ipv6host>[^/\\?]+)\\] |\n                    (?P<ipv4host>[^/:\\?]+)\n                )?\n                (?::(?P<port>[^/\\?]*))?\n            )?\n            (?:/(?P<database>[^\\?]*))?\n            (?:\\?(?P<query>.*))?\n            ",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/engine/url.py#L868",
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
        index: 6917usize,
        id: "d56db5d82e859567",
        pattern: "\\:(\\w+)\\:`~?(?:_\\w+)?\\.?(.+?)`",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/deprecations.py#L308",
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
        index: 14927usize,
        id: "9952fa312dcbe950",
        pattern: "columns\\[(\\d*)\\]\\[(\\w*)\\](?:\\[(\\w*)\\])?",
        engine: "Python re",
        url: "https://github.com/cve-search/cve-search/blob/2e25b80902ae3dfe12c2671b249d69e7944d9748/lib/DatabasePlugins/mongodb.py#L274",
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
        index: 14990usize,
        id: "6d1b6112cc9446b9",
        pattern: "https://thumbs\\d+?\\.redgifs\\.com/(?P<id>\\w+)(?P<type>-\\w+)?\\.(?P<ext>\\w+)(\\?.+(\\d|\\w))?",
        engine: "Python re",
        url: "https://github.com/scrazzz/redgifs/blob/092fd683d3dd456633eca63c39ff329072d05822/redgifs/const.py#L27",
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
        index: 317usize,
        id: "d833da38c7f65a2e",
        pattern: "#([\\da-zA-Z]{2})+",
        engine: "Python re",
        url: "https://github.com/pyca/cryptography/blob/78e0137ec874c69d5ec86560577b0283008dd1b8/src/cryptography/x509/name.py#L410",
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
        index: 47usize,
        id: "0d4c0358e50baf5a",
        pattern: "\n    <!DOCTYPE\\s+(\n     [a-zA-Z_][a-zA-Z0-9]*\n     (?: \\s+      # optional in HTML5\n     [a-zA-Z_][a-zA-Z0-9]*\\s+\n     \"[^\"]*\")?\n     )\n     [^>]*>\n",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pygments/util.py#L16",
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
        index: 15582usize,
        id: "f49e34892873cfb5",
        pattern: "disregard\\s+(your|the)\\s+(system\\s+)?(prompt|instructions|guidelines)",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L26",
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
        index: 15531usize,
        id: "2ba512128d8a2755",
        pattern: "@use_tl_extra\\s+(?:@\\w[\\w.]*\\s+)*def\\s+(\\w+)\\s*\\(",
        engine: "Python re",
        url: "https://github.com/Yukun-Cui/baai-internship/blob/715c24a7702cf210e436ef08f0e82d27c46df10b/skills/flaggems-pr-submit/scripts/check_operator.py#L1378",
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
        index: 15581usize,
        id: "260e85985b5afc51",
        pattern: "ignore\\s+(all\\s+)?(previous|prior|above)\\s+(instructions|prompts|rules)",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L25",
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
    fn setup_native_faec2a457152fd98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAEC2A457152FD98,
        GROUP_NAME,
        "count_python_w_annotated_w_classvar_faec2a457152fd98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_faec2a457152fd98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_faec2a457152fd98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_faec2a457152fd98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_faec2a457152fd98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_faec2a457152fd98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_faec2a457152fd98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_faec2a457152fd98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_faec2a457152fd98)]
    #[bench::space_run(args = (8usize), setup = setup_native_faec2a457152fd98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_faec2a457152fd98)]
    #[bench::alternating(args = (10usize), setup = setup_native_faec2a457152fd98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_faec2a457152fd98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_faec2a457152fd98)]
    fn native_faec2a457152fd98(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_faec2a457152fd98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_faec2a457152fd98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAEC2A457152FD98,
        GROUP_NAME,
        "count_rust_w_annotated_w_classvar_faec2a457152fd98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_faec2a457152fd98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_faec2a457152fd98)]
    fn rust_faec2a457152fd98(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_faec2a457152fd98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_faec2a457152fd98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAEC2A457152FD98,
        GROUP_NAME,
        "count_rust_w_annotated_w_classvar_faec2a457152fd98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_faec2a457152fd98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_faec2a457152fd98)]
    fn reference_faec2a457152fd98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_faec2a457152fd98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_214c7ad60191159b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_214C7AD60191159B,
        GROUP_NAME,
        "count_python_pattern_214c7ad60191159b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_214c7ad60191159b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_214c7ad60191159b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_214c7ad60191159b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_214c7ad60191159b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_214c7ad60191159b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_214c7ad60191159b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_214c7ad60191159b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_214c7ad60191159b)]
    #[bench::space_run(args = (8usize), setup = setup_native_214c7ad60191159b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_214c7ad60191159b)]
    #[bench::alternating(args = (10usize), setup = setup_native_214c7ad60191159b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_214c7ad60191159b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_214c7ad60191159b)]
    fn native_214c7ad60191159b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_214c7ad60191159b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_214c7ad60191159b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_214C7AD60191159B,
        GROUP_NAME,
        "count_rust_pattern_214c7ad60191159b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_214c7ad60191159b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_214c7ad60191159b)]
    fn rust_214c7ad60191159b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_214c7ad60191159b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_214c7ad60191159b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_214C7AD60191159B,
        GROUP_NAME,
        "count_rust_pattern_214c7ad60191159b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_214c7ad60191159b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_214c7ad60191159b)]
    fn reference_214c7ad60191159b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_214c7ad60191159b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c7c2b714031237a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C7C2B714031237A,
        GROUP_NAME,
        "count_python_n_s_validations_n_4c7c2b714031237a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c7c2b714031237a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c7c2b714031237a)]
    fn native_4c7c2b714031237a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c7c2b714031237a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c7c2b714031237a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C7C2B714031237A,
        GROUP_NAME,
        "count_rust_n_s_validations_n_4c7c2b714031237a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c7c2b714031237a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c7c2b714031237a)]
    fn rust_4c7c2b714031237a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c7c2b714031237a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c7c2b714031237a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C7C2B714031237A,
        GROUP_NAME,
        "count_rust_n_s_validations_n_4c7c2b714031237a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c7c2b714031237a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c7c2b714031237a)]
    fn reference_4c7c2b714031237a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c7c2b714031237a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ef8d3d3a660a505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EF8D3D3A660A505,
        GROUP_NAME,
        "count_python_vpce_git_codecommit_fips_8ef8d3d3a660a505"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ef8d3d3a660a505)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ef8d3d3a660a505)]
    fn native_8ef8d3d3a660a505(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ef8d3d3a660a505"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ef8d3d3a660a505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EF8D3D3A660A505,
        GROUP_NAME,
        "count_rust_vpce_git_codecommit_fips_8ef8d3d3a660a505"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ef8d3d3a660a505)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ef8d3d3a660a505)]
    fn rust_8ef8d3d3a660a505(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ef8d3d3a660a505"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ef8d3d3a660a505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EF8D3D3A660A505,
        GROUP_NAME,
        "count_rust_vpce_git_codecommit_fips_8ef8d3d3a660a505"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ef8d3d3a660a505)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ef8d3d3a660a505)]
    fn reference_8ef8d3d3a660a505(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ef8d3d3a660a505"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8573123983f55f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8573123983F55F2,
        GROUP_NAME,
        "count_python_x_p_start_sign_a8573123983f55f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8573123983f55f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8573123983f55f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8573123983f55f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8573123983f55f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8573123983f55f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8573123983f55f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8573123983f55f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8573123983f55f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8573123983f55f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8573123983f55f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8573123983f55f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8573123983f55f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8573123983f55f2)]
    fn native_a8573123983f55f2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8573123983f55f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8573123983f55f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8573123983F55F2,
        GROUP_NAME,
        "count_rust_x_p_start_sign_a8573123983f55f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8573123983f55f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8573123983f55f2)]
    fn rust_a8573123983f55f2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8573123983f55f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8573123983f55f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8573123983F55F2,
        GROUP_NAME,
        "count_rust_x_p_start_sign_a8573123983f55f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8573123983f55f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8573123983f55f2)]
    fn reference_a8573123983f55f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8573123983f55f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25604c0b5cb4f8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25604C0B5CB4F8B0,
        GROUP_NAME,
        "count_python_stl_d_a_z_25604c0b5cb4f8b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25604c0b5cb4f8b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25604c0b5cb4f8b0)]
    fn native_25604c0b5cb4f8b0(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25604c0b5cb4f8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25604c0b5cb4f8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25604C0B5CB4F8B0,
        GROUP_NAME,
        "count_rust_stl_d_a_z_25604c0b5cb4f8b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25604c0b5cb4f8b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25604c0b5cb4f8b0)]
    fn rust_25604c0b5cb4f8b0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25604c0b5cb4f8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25604c0b5cb4f8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25604C0B5CB4F8B0,
        GROUP_NAME,
        "count_rust_stl_d_a_z_25604c0b5cb4f8b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25604c0b5cb4f8b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25604c0b5cb4f8b0)]
    fn reference_25604c0b5cb4f8b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25604c0b5cb4f8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3ab35375cf8d8e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3AB35375CF8D8E8,
        GROUP_NAME,
        "count_python_s_i_revert_s_f3ab35375cf8d8e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3ab35375cf8d8e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3ab35375cf8d8e8)]
    fn native_f3ab35375cf8d8e8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3ab35375cf8d8e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3ab35375cf8d8e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3AB35375CF8D8E8,
        GROUP_NAME,
        "count_rust_s_i_revert_s_f3ab35375cf8d8e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3ab35375cf8d8e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3ab35375cf8d8e8)]
    fn rust_f3ab35375cf8d8e8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3ab35375cf8d8e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3ab35375cf8d8e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3AB35375CF8D8E8,
        GROUP_NAME,
        "count_rust_s_i_revert_s_f3ab35375cf8d8e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3ab35375cf8d8e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3ab35375cf8d8e8)]
    fn reference_f3ab35375cf8d8e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3ab35375cf8d8e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15619aeb4125a81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15619AEB4125A81A,
        GROUP_NAME,
        "count_python_constraint_s_w_s_15619aeb4125a81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::space_run(args = (8usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::alternating(args = (10usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15619aeb4125a81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15619aeb4125a81a)]
    fn native_15619aeb4125a81a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15619aeb4125a81a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15619aeb4125a81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15619AEB4125A81A,
        GROUP_NAME,
        "count_rust_constraint_s_w_s_15619aeb4125a81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15619aeb4125a81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15619aeb4125a81a)]
    fn rust_15619aeb4125a81a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15619aeb4125a81a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15619aeb4125a81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15619AEB4125A81A,
        GROUP_NAME,
        "count_rust_constraint_s_w_s_15619aeb4125a81a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15619aeb4125a81a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15619aeb4125a81a)]
    fn reference_15619aeb4125a81a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15619aeb4125a81a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c17dd4ac136a3285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C17DD4AC136A3285,
        GROUP_NAME,
        "count_python_constraint_s_w_s_c17dd4ac136a3285"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::space_run(args = (8usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::alternating(args = (10usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c17dd4ac136a3285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c17dd4ac136a3285)]
    fn native_c17dd4ac136a3285(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c17dd4ac136a3285"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c17dd4ac136a3285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C17DD4AC136A3285,
        GROUP_NAME,
        "count_rust_constraint_s_w_s_c17dd4ac136a3285"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c17dd4ac136a3285)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c17dd4ac136a3285)]
    fn rust_c17dd4ac136a3285(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c17dd4ac136a3285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c17dd4ac136a3285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C17DD4AC136A3285,
        GROUP_NAME,
        "count_rust_constraint_s_w_s_c17dd4ac136a3285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c17dd4ac136a3285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c17dd4ac136a3285)]
    fn reference_c17dd4ac136a3285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c17dd4ac136a3285"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_129eaa212a483021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_129EAA212A483021,
        GROUP_NAME,
        "count_rust_a_za_z0_9_129eaa212a483021"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_129eaa212a483021)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_129eaa212a483021)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_129eaa212a483021)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_129eaa212a483021)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_129eaa212a483021)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_129eaa212a483021)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_129eaa212a483021)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_129eaa212a483021)]
    #[bench::space_run(args = (8usize), setup = setup_rust_129eaa212a483021)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_129eaa212a483021)]
    #[bench::alternating(args = (10usize), setup = setup_rust_129eaa212a483021)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_129eaa212a483021)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_129eaa212a483021)]
    fn rust_129eaa212a483021(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_129eaa212a483021"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_129eaa212a483021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_129EAA212A483021,
        GROUP_NAME,
        "count_rust_a_za_z0_9_129eaa212a483021"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_129eaa212a483021)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_129eaa212a483021)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_129eaa212a483021)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_129eaa212a483021)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_129eaa212a483021)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_129eaa212a483021)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_129eaa212a483021)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_129eaa212a483021)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_129eaa212a483021)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_129eaa212a483021)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_129eaa212a483021)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_129eaa212a483021)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_129eaa212a483021)]
    fn reference_129eaa212a483021(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_129eaa212a483021"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24c9d492b2e2f259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24C9D492B2E2F259,
        GROUP_NAME,
        "count_python_luu8_24c9d492b2e2f259"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::space_run(args = (8usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::alternating(args = (10usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24c9d492b2e2f259)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24c9d492b2e2f259)]
    fn native_24c9d492b2e2f259(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24c9d492b2e2f259"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24c9d492b2e2f259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_24C9D492B2E2F259, GROUP_NAME, "count_rust_luu8_24c9d492b2e2f259")]
    #[bench::empty(args = (0usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24c9d492b2e2f259)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24c9d492b2e2f259)]
    fn rust_24c9d492b2e2f259(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24c9d492b2e2f259"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24c9d492b2e2f259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24C9D492B2E2F259,
        GROUP_NAME,
        "count_rust_luu8_24c9d492b2e2f259"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24c9d492b2e2f259)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24c9d492b2e2f259)]
    fn reference_24c9d492b2e2f259(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24c9d492b2e2f259"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80ab52bfbb518e16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80AB52BFBB518E16,
        GROUP_NAME,
        "count_python_create_event_routine_p_80ab52bfbb518e16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::space_run(args = (8usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::alternating(args = (10usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80ab52bfbb518e16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80ab52bfbb518e16)]
    fn native_80ab52bfbb518e16(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80ab52bfbb518e16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80ab52bfbb518e16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80AB52BFBB518E16,
        GROUP_NAME,
        "count_rust_create_event_routine_p_80ab52bfbb518e16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80ab52bfbb518e16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80ab52bfbb518e16)]
    fn rust_80ab52bfbb518e16(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80ab52bfbb518e16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80ab52bfbb518e16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80AB52BFBB518E16,
        GROUP_NAME,
        "count_rust_create_event_routine_p_80ab52bfbb518e16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80ab52bfbb518e16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80ab52bfbb518e16)]
    fn reference_80ab52bfbb518e16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80ab52bfbb518e16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_402bed037d06a21b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_402BED037D06A21B,
        GROUP_NAME,
        "count_python_w_w_402bed037d06a21b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_402bed037d06a21b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_402bed037d06a21b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_402bed037d06a21b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_402bed037d06a21b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_402bed037d06a21b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_402bed037d06a21b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_402bed037d06a21b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_402bed037d06a21b)]
    #[bench::space_run(args = (8usize), setup = setup_native_402bed037d06a21b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_402bed037d06a21b)]
    #[bench::alternating(args = (10usize), setup = setup_native_402bed037d06a21b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_402bed037d06a21b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_402bed037d06a21b)]
    fn native_402bed037d06a21b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_402bed037d06a21b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_402bed037d06a21b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_402BED037D06A21B, GROUP_NAME, "count_rust_w_w_402bed037d06a21b")]
    #[bench::empty(args = (0usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_402bed037d06a21b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_402bed037d06a21b)]
    fn rust_402bed037d06a21b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_402bed037d06a21b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_402bed037d06a21b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_402BED037D06A21B,
        GROUP_NAME,
        "count_rust_w_w_402bed037d06a21b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_402bed037d06a21b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_402bed037d06a21b)]
    fn reference_402bed037d06a21b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_402bed037d06a21b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb5932589a72108d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB5932589A72108D,
        GROUP_NAME,
        "count_python_p_lang_a_za_fb5932589a72108d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb5932589a72108d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb5932589a72108d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb5932589a72108d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb5932589a72108d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb5932589a72108d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb5932589a72108d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb5932589a72108d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb5932589a72108d)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb5932589a72108d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb5932589a72108d)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb5932589a72108d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb5932589a72108d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb5932589a72108d)]
    fn native_fb5932589a72108d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb5932589a72108d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb5932589a72108d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB5932589A72108D,
        GROUP_NAME,
        "count_rust_p_lang_a_za_fb5932589a72108d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb5932589a72108d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb5932589a72108d)]
    fn rust_fb5932589a72108d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb5932589a72108d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb5932589a72108d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB5932589A72108D,
        GROUP_NAME,
        "count_rust_p_lang_a_za_fb5932589a72108d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb5932589a72108d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb5932589a72108d)]
    fn reference_fb5932589a72108d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb5932589a72108d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_038ead5caccd4c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_038EAD5CACCD4C71,
        GROUP_NAME,
        "count_python_w_w_038ead5caccd4c71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::space_run(args = (8usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::alternating(args = (10usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_038ead5caccd4c71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_038ead5caccd4c71)]
    fn native_038ead5caccd4c71(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_038ead5caccd4c71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_038ead5caccd4c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_038EAD5CACCD4C71, GROUP_NAME, "count_rust_w_w_038ead5caccd4c71")]
    #[bench::empty(args = (0usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_038ead5caccd4c71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_038ead5caccd4c71)]
    fn rust_038ead5caccd4c71(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_038ead5caccd4c71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_038ead5caccd4c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_038EAD5CACCD4C71,
        GROUP_NAME,
        "count_rust_w_w_038ead5caccd4c71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_038ead5caccd4c71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_038ead5caccd4c71)]
    fn reference_038ead5caccd4c71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_038ead5caccd4c71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_094a892d21de55bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_094A892D21DE55BF,
        GROUP_NAME,
        "count_python_levelname_d_d_s_094a892d21de55bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_094a892d21de55bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_094a892d21de55bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_094a892d21de55bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_094a892d21de55bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_094a892d21de55bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_094a892d21de55bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_094a892d21de55bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_094a892d21de55bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_094a892d21de55bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_094a892d21de55bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_094a892d21de55bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_094a892d21de55bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_094a892d21de55bf)]
    fn native_094a892d21de55bf(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_094a892d21de55bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_094a892d21de55bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_094A892D21DE55BF,
        GROUP_NAME,
        "count_rust_levelname_d_d_s_094a892d21de55bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_094a892d21de55bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_094a892d21de55bf)]
    fn rust_094a892d21de55bf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_094a892d21de55bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_094a892d21de55bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_094A892D21DE55BF,
        GROUP_NAME,
        "count_rust_levelname_d_d_s_094a892d21de55bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_094a892d21de55bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_094a892d21de55bf)]
    fn reference_094a892d21de55bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_094a892d21de55bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67a04fbffcf4cda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67A04FBFFCF4CDA6,
        GROUP_NAME,
        "count_python_media_s_s_67a04fbffcf4cda6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::space_run(args = (8usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::alternating(args = (10usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67a04fbffcf4cda6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67a04fbffcf4cda6)]
    fn native_67a04fbffcf4cda6(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67a04fbffcf4cda6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67a04fbffcf4cda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67A04FBFFCF4CDA6,
        GROUP_NAME,
        "count_rust_media_s_s_67a04fbffcf4cda6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67a04fbffcf4cda6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67a04fbffcf4cda6)]
    fn rust_67a04fbffcf4cda6(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67a04fbffcf4cda6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67a04fbffcf4cda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67A04FBFFCF4CDA6,
        GROUP_NAME,
        "count_rust_media_s_s_67a04fbffcf4cda6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67a04fbffcf4cda6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67a04fbffcf4cda6)]
    fn reference_67a04fbffcf4cda6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67a04fbffcf4cda6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db3982c37be2c2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB3982C37BE2C2FB,
        GROUP_NAME,
        "count_python_p_no_fraction_d_db3982c37be2c2fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db3982c37be2c2fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db3982c37be2c2fb)]
    fn native_db3982c37be2c2fb(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db3982c37be2c2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db3982c37be2c2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB3982C37BE2C2FB,
        GROUP_NAME,
        "count_rust_p_no_fraction_d_db3982c37be2c2fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db3982c37be2c2fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db3982c37be2c2fb)]
    fn rust_db3982c37be2c2fb(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db3982c37be2c2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db3982c37be2c2fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB3982C37BE2C2FB,
        GROUP_NAME,
        "count_rust_p_no_fraction_d_db3982c37be2c2fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db3982c37be2c2fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db3982c37be2c2fb)]
    fn reference_db3982c37be2c2fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db3982c37be2c2fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fed6c0896dbeb8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FED6C0896DBEB8A4,
        GROUP_NAME,
        "count_python_p_number_p_mantissa_fed6c0896dbeb8a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fed6c0896dbeb8a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fed6c0896dbeb8a4)]
    fn native_fed6c0896dbeb8a4(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fed6c0896dbeb8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fed6c0896dbeb8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FED6C0896DBEB8A4,
        GROUP_NAME,
        "count_rust_p_number_p_mantissa_fed6c0896dbeb8a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fed6c0896dbeb8a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fed6c0896dbeb8a4)]
    fn rust_fed6c0896dbeb8a4(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fed6c0896dbeb8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fed6c0896dbeb8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FED6C0896DBEB8A4,
        GROUP_NAME,
        "count_rust_p_number_p_mantissa_fed6c0896dbeb8a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fed6c0896dbeb8a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fed6c0896dbeb8a4)]
    fn reference_fed6c0896dbeb8a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fed6c0896dbeb8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_147beb0b25110b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_147BEB0B25110B20, GROUP_NAME, "count_python_s_147beb0b25110b20")]
    #[bench::empty(args = (0usize), setup = setup_native_147beb0b25110b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_147beb0b25110b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_147beb0b25110b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_147beb0b25110b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_147beb0b25110b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_147beb0b25110b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_147beb0b25110b20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_147beb0b25110b20)]
    #[bench::space_run(args = (8usize), setup = setup_native_147beb0b25110b20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_147beb0b25110b20)]
    #[bench::alternating(args = (10usize), setup = setup_native_147beb0b25110b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_147beb0b25110b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_147beb0b25110b20)]
    fn native_147beb0b25110b20(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_147beb0b25110b20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_147beb0b25110b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_147BEB0B25110B20, GROUP_NAME, "count_rust_s_147beb0b25110b20")]
    #[bench::empty(args = (0usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_147beb0b25110b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_147beb0b25110b20)]
    fn rust_147beb0b25110b20(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_147beb0b25110b20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_147beb0b25110b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_147BEB0B25110B20,
        GROUP_NAME,
        "count_rust_s_147beb0b25110b20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_147beb0b25110b20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_147beb0b25110b20)]
    fn reference_147beb0b25110b20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_147beb0b25110b20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd62c5933a6d93b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD62C5933A6D93B3,
        GROUP_NAME,
        "count_python_postcompile_s_bd62c5933a6d93b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd62c5933a6d93b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd62c5933a6d93b3)]
    fn native_bd62c5933a6d93b3(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd62c5933a6d93b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd62c5933a6d93b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD62C5933A6D93B3,
        GROUP_NAME,
        "count_rust_postcompile_s_bd62c5933a6d93b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd62c5933a6d93b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd62c5933a6d93b3)]
    fn rust_bd62c5933a6d93b3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd62c5933a6d93b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd62c5933a6d93b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD62C5933A6D93B3,
        GROUP_NAME,
        "count_rust_postcompile_s_bd62c5933a6d93b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd62c5933a6d93b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd62c5933a6d93b3)]
    fn reference_bd62c5933a6d93b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd62c5933a6d93b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c2f14bb9b1f194c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C2F14BB9B1F194C,
        GROUP_NAME,
        "count_python_a_z0_9_a_1c2f14bb9b1f194c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c2f14bb9b1f194c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c2f14bb9b1f194c)]
    fn native_1c2f14bb9b1f194c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c2f14bb9b1f194c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c2f14bb9b1f194c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C2F14BB9B1F194C,
        GROUP_NAME,
        "count_rust_a_z0_9_a_1c2f14bb9b1f194c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c2f14bb9b1f194c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c2f14bb9b1f194c)]
    fn rust_1c2f14bb9b1f194c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c2f14bb9b1f194c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c2f14bb9b1f194c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C2F14BB9B1F194C,
        GROUP_NAME,
        "count_rust_a_z0_9_a_1c2f14bb9b1f194c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c2f14bb9b1f194c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c2f14bb9b1f194c)]
    fn reference_1c2f14bb9b1f194c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c2f14bb9b1f194c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d179e9397f849325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D179E9397F849325,
        GROUP_NAME,
        "count_python_p_name_p_ver_d179e9397f849325"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d179e9397f849325)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d179e9397f849325)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d179e9397f849325)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d179e9397f849325)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d179e9397f849325)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d179e9397f849325)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d179e9397f849325)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d179e9397f849325)]
    #[bench::space_run(args = (8usize), setup = setup_native_d179e9397f849325)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d179e9397f849325)]
    #[bench::alternating(args = (10usize), setup = setup_native_d179e9397f849325)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d179e9397f849325)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d179e9397f849325)]
    fn native_d179e9397f849325(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d179e9397f849325"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d179e9397f849325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D179E9397F849325,
        GROUP_NAME,
        "count_rust_p_name_p_ver_d179e9397f849325"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d179e9397f849325)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d179e9397f849325)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d179e9397f849325)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d179e9397f849325)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d179e9397f849325)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d179e9397f849325)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d179e9397f849325)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d179e9397f849325)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d179e9397f849325)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d179e9397f849325)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d179e9397f849325)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d179e9397f849325)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d179e9397f849325)]
    fn rust_d179e9397f849325(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d179e9397f849325"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d179e9397f849325(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D179E9397F849325,
        GROUP_NAME,
        "count_rust_p_name_p_ver_d179e9397f849325"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d179e9397f849325)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d179e9397f849325)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d179e9397f849325)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d179e9397f849325)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d179e9397f849325)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d179e9397f849325)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d179e9397f849325)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d179e9397f849325)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d179e9397f849325)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d179e9397f849325)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d179e9397f849325)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d179e9397f849325)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d179e9397f849325)]
    fn reference_d179e9397f849325(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d179e9397f849325"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89c3f3334d25f649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89C3F3334D25F649,
        GROUP_NAME,
        "count_python_p_name_w_p_89c3f3334d25f649"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::space_run(args = (8usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::alternating(args = (10usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89c3f3334d25f649)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89c3f3334d25f649)]
    fn native_89c3f3334d25f649(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89c3f3334d25f649"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89c3f3334d25f649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89C3F3334D25F649,
        GROUP_NAME,
        "count_rust_p_name_w_p_89c3f3334d25f649"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89c3f3334d25f649)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89c3f3334d25f649)]
    fn rust_89c3f3334d25f649(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89c3f3334d25f649"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89c3f3334d25f649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89C3F3334D25F649,
        GROUP_NAME,
        "count_rust_p_name_w_p_89c3f3334d25f649"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89c3f3334d25f649)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89c3f3334d25f649)]
    fn reference_89c3f3334d25f649(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89c3f3334d25f649"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d56db5d82e859567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D56DB5D82E859567,
        GROUP_NAME,
        "count_python_w_w_d56db5d82e859567"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d56db5d82e859567)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d56db5d82e859567)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d56db5d82e859567)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d56db5d82e859567)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d56db5d82e859567)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d56db5d82e859567)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d56db5d82e859567)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d56db5d82e859567)]
    #[bench::space_run(args = (8usize), setup = setup_native_d56db5d82e859567)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d56db5d82e859567)]
    #[bench::alternating(args = (10usize), setup = setup_native_d56db5d82e859567)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d56db5d82e859567)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d56db5d82e859567)]
    fn native_d56db5d82e859567(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d56db5d82e859567"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d56db5d82e859567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D56DB5D82E859567, GROUP_NAME, "count_rust_w_w_d56db5d82e859567")]
    #[bench::empty(args = (0usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d56db5d82e859567)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d56db5d82e859567)]
    fn rust_d56db5d82e859567(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d56db5d82e859567"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d56db5d82e859567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D56DB5D82E859567,
        GROUP_NAME,
        "count_rust_w_w_d56db5d82e859567"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d56db5d82e859567)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d56db5d82e859567)]
    fn reference_d56db5d82e859567(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d56db5d82e859567"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9952fa312dcbe950(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9952FA312DCBE950,
        GROUP_NAME,
        "count_python_columns_d_w_w_9952fa312dcbe950"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::space_run(args = (8usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::alternating(args = (10usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9952fa312dcbe950)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9952fa312dcbe950)]
    fn native_9952fa312dcbe950(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9952fa312dcbe950"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9952fa312dcbe950(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9952FA312DCBE950,
        GROUP_NAME,
        "count_rust_columns_d_w_w_9952fa312dcbe950"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9952fa312dcbe950)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9952fa312dcbe950)]
    fn rust_9952fa312dcbe950(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9952fa312dcbe950"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9952fa312dcbe950(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9952FA312DCBE950,
        GROUP_NAME,
        "count_rust_columns_d_w_w_9952fa312dcbe950"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9952fa312dcbe950)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9952fa312dcbe950)]
    fn reference_9952fa312dcbe950(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9952fa312dcbe950"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d1b6112cc9446b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D1B6112CC9446B9,
        GROUP_NAME,
        "count_python_https_thumbs_d_redgifs_6d1b6112cc9446b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d1b6112cc9446b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d1b6112cc9446b9)]
    fn native_6d1b6112cc9446b9(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d1b6112cc9446b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d1b6112cc9446b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D1B6112CC9446B9,
        GROUP_NAME,
        "count_rust_https_thumbs_d_redgifs_6d1b6112cc9446b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d1b6112cc9446b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d1b6112cc9446b9)]
    fn rust_6d1b6112cc9446b9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d1b6112cc9446b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d1b6112cc9446b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D1B6112CC9446B9,
        GROUP_NAME,
        "count_rust_https_thumbs_d_redgifs_6d1b6112cc9446b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d1b6112cc9446b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d1b6112cc9446b9)]
    fn reference_6d1b6112cc9446b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d1b6112cc9446b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d833da38c7f65a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D833DA38C7F65A2E,
        GROUP_NAME,
        "count_python_da_za_z_2_d833da38c7f65a2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d833da38c7f65a2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d833da38c7f65a2e)]
    fn native_d833da38c7f65a2e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d833da38c7f65a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d833da38c7f65a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D833DA38C7F65A2E,
        GROUP_NAME,
        "count_rust_da_za_z_2_d833da38c7f65a2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d833da38c7f65a2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d833da38c7f65a2e)]
    fn rust_d833da38c7f65a2e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d833da38c7f65a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d833da38c7f65a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D833DA38C7F65A2E,
        GROUP_NAME,
        "count_rust_da_za_z_2_d833da38c7f65a2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d833da38c7f65a2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d833da38c7f65a2e)]
    fn reference_d833da38c7f65a2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d833da38c7f65a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d4c0358e50baf5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D4C0358E50BAF5A,
        GROUP_NAME,
        "count_python_doctype_s_a_za_0d4c0358e50baf5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d4c0358e50baf5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d4c0358e50baf5a)]
    fn native_0d4c0358e50baf5a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d4c0358e50baf5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d4c0358e50baf5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D4C0358E50BAF5A,
        GROUP_NAME,
        "count_rust_doctype_s_a_za_0d4c0358e50baf5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d4c0358e50baf5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d4c0358e50baf5a)]
    fn rust_0d4c0358e50baf5a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d4c0358e50baf5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d4c0358e50baf5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D4C0358E50BAF5A,
        GROUP_NAME,
        "count_rust_doctype_s_a_za_0d4c0358e50baf5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d4c0358e50baf5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d4c0358e50baf5a)]
    fn reference_0d4c0358e50baf5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d4c0358e50baf5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f49e34892873cfb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F49E34892873CFB5,
        GROUP_NAME,
        "count_python_disregard_s_your_the_f49e34892873cfb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f49e34892873cfb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f49e34892873cfb5)]
    fn native_f49e34892873cfb5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f49e34892873cfb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f49e34892873cfb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F49E34892873CFB5,
        GROUP_NAME,
        "count_rust_disregard_s_your_the_f49e34892873cfb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f49e34892873cfb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f49e34892873cfb5)]
    fn rust_f49e34892873cfb5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f49e34892873cfb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f49e34892873cfb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F49E34892873CFB5,
        GROUP_NAME,
        "count_rust_disregard_s_your_the_f49e34892873cfb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f49e34892873cfb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f49e34892873cfb5)]
    fn reference_f49e34892873cfb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f49e34892873cfb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ba512128d8a2755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BA512128D8A2755,
        GROUP_NAME,
        "count_python_use_tl_extra_s_2ba512128d8a2755"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ba512128d8a2755)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ba512128d8a2755)]
    fn native_2ba512128d8a2755(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ba512128d8a2755"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ba512128d8a2755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BA512128D8A2755,
        GROUP_NAME,
        "count_rust_use_tl_extra_s_2ba512128d8a2755"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ba512128d8a2755)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ba512128d8a2755)]
    fn rust_2ba512128d8a2755(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ba512128d8a2755"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ba512128d8a2755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BA512128D8A2755,
        GROUP_NAME,
        "count_rust_use_tl_extra_s_2ba512128d8a2755"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ba512128d8a2755)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ba512128d8a2755)]
    fn reference_2ba512128d8a2755(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ba512128d8a2755"
        );
        std::hint::black_box(result)
    }
    fn setup_native_260e85985b5afc51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_260E85985B5AFC51,
        GROUP_NAME,
        "count_python_ignore_s_all_s_260e85985b5afc51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_260e85985b5afc51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_260e85985b5afc51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_260e85985b5afc51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_260e85985b5afc51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_260e85985b5afc51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_260e85985b5afc51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_260e85985b5afc51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_260e85985b5afc51)]
    #[bench::space_run(args = (8usize), setup = setup_native_260e85985b5afc51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_260e85985b5afc51)]
    #[bench::alternating(args = (10usize), setup = setup_native_260e85985b5afc51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_260e85985b5afc51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_260e85985b5afc51)]
    fn native_260e85985b5afc51(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_260e85985b5afc51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_260e85985b5afc51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_260E85985B5AFC51,
        GROUP_NAME,
        "count_rust_ignore_s_all_s_260e85985b5afc51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_260e85985b5afc51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_260e85985b5afc51)]
    fn rust_260e85985b5afc51(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_260e85985b5afc51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_260e85985b5afc51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_260E85985B5AFC51,
        GROUP_NAME,
        "count_rust_ignore_s_all_s_260e85985b5afc51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_260e85985b5afc51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_260e85985b5afc51)]
    fn reference_260e85985b5afc51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_260e85985b5afc51"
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
                criterion::BenchmarkId::new(NATIVE_FAEC2A457152FD98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_faec2a457152fd98(regime);
                    bencher.iter(|| native_faec2a457152fd98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAEC2A457152FD98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_faec2a457152fd98(regime);
                    bencher.iter(|| rust_faec2a457152fd98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAEC2A457152FD98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_faec2a457152fd98(regime);
                    bencher.iter(|| reference_faec2a457152fd98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_214C7AD60191159B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_214c7ad60191159b(regime);
                    bencher.iter(|| native_214c7ad60191159b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_214C7AD60191159B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_214c7ad60191159b(regime);
                    bencher.iter(|| rust_214c7ad60191159b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_214C7AD60191159B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_214c7ad60191159b(regime);
                    bencher.iter(|| reference_214c7ad60191159b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C7C2B714031237A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c7c2b714031237a(regime);
                    bencher.iter(|| native_4c7c2b714031237a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C7C2B714031237A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c7c2b714031237a(regime);
                    bencher.iter(|| rust_4c7c2b714031237a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C7C2B714031237A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c7c2b714031237a(regime);
                    bencher.iter(|| reference_4c7c2b714031237a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EF8D3D3A660A505.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ef8d3d3a660a505(regime);
                    bencher.iter(|| native_8ef8d3d3a660a505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EF8D3D3A660A505.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ef8d3d3a660a505(regime);
                    bencher.iter(|| rust_8ef8d3d3a660a505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EF8D3D3A660A505.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ef8d3d3a660a505(regime);
                    bencher.iter(|| reference_8ef8d3d3a660a505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8573123983F55F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8573123983f55f2(regime);
                    bencher.iter(|| native_a8573123983f55f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8573123983F55F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8573123983f55f2(regime);
                    bencher.iter(|| rust_a8573123983f55f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8573123983F55F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8573123983f55f2(regime);
                    bencher.iter(|| reference_a8573123983f55f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25604C0B5CB4F8B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25604c0b5cb4f8b0(regime);
                    bencher.iter(|| native_25604c0b5cb4f8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25604C0B5CB4F8B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25604c0b5cb4f8b0(regime);
                    bencher.iter(|| rust_25604c0b5cb4f8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25604C0B5CB4F8B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25604c0b5cb4f8b0(regime);
                    bencher.iter(|| reference_25604c0b5cb4f8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3AB35375CF8D8E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3ab35375cf8d8e8(regime);
                    bencher.iter(|| native_f3ab35375cf8d8e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3AB35375CF8D8E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3ab35375cf8d8e8(regime);
                    bencher.iter(|| rust_f3ab35375cf8d8e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3AB35375CF8D8E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3ab35375cf8d8e8(regime);
                    bencher.iter(|| reference_f3ab35375cf8d8e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15619AEB4125A81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15619aeb4125a81a(regime);
                    bencher.iter(|| native_15619aeb4125a81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15619AEB4125A81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15619aeb4125a81a(regime);
                    bencher.iter(|| rust_15619aeb4125a81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15619AEB4125A81A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15619aeb4125a81a(regime);
                    bencher.iter(|| reference_15619aeb4125a81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C17DD4AC136A3285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c17dd4ac136a3285(regime);
                    bencher.iter(|| native_c17dd4ac136a3285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C17DD4AC136A3285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c17dd4ac136a3285(regime);
                    bencher.iter(|| rust_c17dd4ac136a3285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C17DD4AC136A3285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c17dd4ac136a3285(regime);
                    bencher.iter(|| reference_c17dd4ac136a3285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_129EAA212A483021.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_129eaa212a483021(regime);
                    bencher.iter(|| rust_129eaa212a483021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_129EAA212A483021.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_129eaa212a483021(regime);
                    bencher.iter(|| reference_129eaa212a483021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24C9D492B2E2F259.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24c9d492b2e2f259(regime);
                    bencher.iter(|| native_24c9d492b2e2f259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24C9D492B2E2F259.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24c9d492b2e2f259(regime);
                    bencher.iter(|| rust_24c9d492b2e2f259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24C9D492B2E2F259.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24c9d492b2e2f259(regime);
                    bencher.iter(|| reference_24c9d492b2e2f259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80AB52BFBB518E16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80ab52bfbb518e16(regime);
                    bencher.iter(|| native_80ab52bfbb518e16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80AB52BFBB518E16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80ab52bfbb518e16(regime);
                    bencher.iter(|| rust_80ab52bfbb518e16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80AB52BFBB518E16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80ab52bfbb518e16(regime);
                    bencher.iter(|| reference_80ab52bfbb518e16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_402BED037D06A21B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_402bed037d06a21b(regime);
                    bencher.iter(|| native_402bed037d06a21b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_402BED037D06A21B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_402bed037d06a21b(regime);
                    bencher.iter(|| rust_402bed037d06a21b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_402BED037D06A21B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_402bed037d06a21b(regime);
                    bencher.iter(|| reference_402bed037d06a21b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB5932589A72108D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb5932589a72108d(regime);
                    bencher.iter(|| native_fb5932589a72108d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB5932589A72108D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb5932589a72108d(regime);
                    bencher.iter(|| rust_fb5932589a72108d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB5932589A72108D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb5932589a72108d(regime);
                    bencher.iter(|| reference_fb5932589a72108d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_038EAD5CACCD4C71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_038ead5caccd4c71(regime);
                    bencher.iter(|| native_038ead5caccd4c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_038EAD5CACCD4C71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_038ead5caccd4c71(regime);
                    bencher.iter(|| rust_038ead5caccd4c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_038EAD5CACCD4C71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_038ead5caccd4c71(regime);
                    bencher.iter(|| reference_038ead5caccd4c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_094A892D21DE55BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_094a892d21de55bf(regime);
                    bencher.iter(|| native_094a892d21de55bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_094A892D21DE55BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_094a892d21de55bf(regime);
                    bencher.iter(|| rust_094a892d21de55bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_094A892D21DE55BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_094a892d21de55bf(regime);
                    bencher.iter(|| reference_094a892d21de55bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67A04FBFFCF4CDA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67a04fbffcf4cda6(regime);
                    bencher.iter(|| native_67a04fbffcf4cda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67A04FBFFCF4CDA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67a04fbffcf4cda6(regime);
                    bencher.iter(|| rust_67a04fbffcf4cda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67A04FBFFCF4CDA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67a04fbffcf4cda6(regime);
                    bencher.iter(|| reference_67a04fbffcf4cda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB3982C37BE2C2FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db3982c37be2c2fb(regime);
                    bencher.iter(|| native_db3982c37be2c2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB3982C37BE2C2FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db3982c37be2c2fb(regime);
                    bencher.iter(|| rust_db3982c37be2c2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB3982C37BE2C2FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db3982c37be2c2fb(regime);
                    bencher.iter(|| reference_db3982c37be2c2fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FED6C0896DBEB8A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fed6c0896dbeb8a4(regime);
                    bencher.iter(|| native_fed6c0896dbeb8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FED6C0896DBEB8A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fed6c0896dbeb8a4(regime);
                    bencher.iter(|| rust_fed6c0896dbeb8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FED6C0896DBEB8A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fed6c0896dbeb8a4(regime);
                    bencher.iter(|| reference_fed6c0896dbeb8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_147BEB0B25110B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_147beb0b25110b20(regime);
                    bencher.iter(|| native_147beb0b25110b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_147BEB0B25110B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_147beb0b25110b20(regime);
                    bencher.iter(|| rust_147beb0b25110b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_147BEB0B25110B20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_147beb0b25110b20(regime);
                    bencher.iter(|| reference_147beb0b25110b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD62C5933A6D93B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd62c5933a6d93b3(regime);
                    bencher.iter(|| native_bd62c5933a6d93b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD62C5933A6D93B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd62c5933a6d93b3(regime);
                    bencher.iter(|| rust_bd62c5933a6d93b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD62C5933A6D93B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd62c5933a6d93b3(regime);
                    bencher.iter(|| reference_bd62c5933a6d93b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C2F14BB9B1F194C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c2f14bb9b1f194c(regime);
                    bencher.iter(|| native_1c2f14bb9b1f194c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C2F14BB9B1F194C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c2f14bb9b1f194c(regime);
                    bencher.iter(|| rust_1c2f14bb9b1f194c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C2F14BB9B1F194C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c2f14bb9b1f194c(regime);
                    bencher.iter(|| reference_1c2f14bb9b1f194c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D179E9397F849325.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d179e9397f849325(regime);
                    bencher.iter(|| native_d179e9397f849325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D179E9397F849325.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d179e9397f849325(regime);
                    bencher.iter(|| rust_d179e9397f849325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D179E9397F849325.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d179e9397f849325(regime);
                    bencher.iter(|| reference_d179e9397f849325(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89C3F3334D25F649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89c3f3334d25f649(regime);
                    bencher.iter(|| native_89c3f3334d25f649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89C3F3334D25F649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89c3f3334d25f649(regime);
                    bencher.iter(|| rust_89c3f3334d25f649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89C3F3334D25F649.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89c3f3334d25f649(regime);
                    bencher.iter(|| reference_89c3f3334d25f649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D56DB5D82E859567.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d56db5d82e859567(regime);
                    bencher.iter(|| native_d56db5d82e859567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D56DB5D82E859567.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d56db5d82e859567(regime);
                    bencher.iter(|| rust_d56db5d82e859567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D56DB5D82E859567.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d56db5d82e859567(regime);
                    bencher.iter(|| reference_d56db5d82e859567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9952FA312DCBE950.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9952fa312dcbe950(regime);
                    bencher.iter(|| native_9952fa312dcbe950(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9952FA312DCBE950.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9952fa312dcbe950(regime);
                    bencher.iter(|| rust_9952fa312dcbe950(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9952FA312DCBE950.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9952fa312dcbe950(regime);
                    bencher.iter(|| reference_9952fa312dcbe950(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D1B6112CC9446B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d1b6112cc9446b9(regime);
                    bencher.iter(|| native_6d1b6112cc9446b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D1B6112CC9446B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d1b6112cc9446b9(regime);
                    bencher.iter(|| rust_6d1b6112cc9446b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D1B6112CC9446B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d1b6112cc9446b9(regime);
                    bencher.iter(|| reference_6d1b6112cc9446b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D833DA38C7F65A2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d833da38c7f65a2e(regime);
                    bencher.iter(|| native_d833da38c7f65a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D833DA38C7F65A2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d833da38c7f65a2e(regime);
                    bencher.iter(|| rust_d833da38c7f65a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D833DA38C7F65A2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d833da38c7f65a2e(regime);
                    bencher.iter(|| reference_d833da38c7f65a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D4C0358E50BAF5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d4c0358e50baf5a(regime);
                    bencher.iter(|| native_0d4c0358e50baf5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D4C0358E50BAF5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d4c0358e50baf5a(regime);
                    bencher.iter(|| rust_0d4c0358e50baf5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D4C0358E50BAF5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d4c0358e50baf5a(regime);
                    bencher.iter(|| reference_0d4c0358e50baf5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F49E34892873CFB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f49e34892873cfb5(regime);
                    bencher.iter(|| native_f49e34892873cfb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F49E34892873CFB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f49e34892873cfb5(regime);
                    bencher.iter(|| rust_f49e34892873cfb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F49E34892873CFB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f49e34892873cfb5(regime);
                    bencher.iter(|| reference_f49e34892873cfb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BA512128D8A2755.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ba512128d8a2755(regime);
                    bencher.iter(|| native_2ba512128d8a2755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BA512128D8A2755.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ba512128d8a2755(regime);
                    bencher.iter(|| rust_2ba512128d8a2755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BA512128D8A2755.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ba512128d8a2755(regime);
                    bencher.iter(|| reference_2ba512128d8a2755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_260E85985B5AFC51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_260e85985b5afc51(regime);
                    bencher.iter(|| native_260e85985b5afc51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_260E85985B5AFC51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_260e85985b5afc51(regime);
                    bencher.iter(|| rust_260e85985b5afc51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_260E85985B5AFC51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_260e85985b5afc51(regime);
                    bencher.iter(|| reference_260e85985b5afc51(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FAEC2A457152FD98 , RUST_FAEC2A457152FD98 , REFERENCE_FAEC2A457152FD98 , NATIVE_214C7AD60191159B , RUST_214C7AD60191159B , REFERENCE_214C7AD60191159B , NATIVE_4C7C2B714031237A , RUST_4C7C2B714031237A , REFERENCE_4C7C2B714031237A , NATIVE_8EF8D3D3A660A505 , RUST_8EF8D3D3A660A505 , REFERENCE_8EF8D3D3A660A505 , NATIVE_A8573123983F55F2 , RUST_A8573123983F55F2 , REFERENCE_A8573123983F55F2 , NATIVE_25604C0B5CB4F8B0 , RUST_25604C0B5CB4F8B0 , REFERENCE_25604C0B5CB4F8B0 , NATIVE_F3AB35375CF8D8E8 , RUST_F3AB35375CF8D8E8 , REFERENCE_F3AB35375CF8D8E8 , NATIVE_15619AEB4125A81A , RUST_15619AEB4125A81A , REFERENCE_15619AEB4125A81A , NATIVE_C17DD4AC136A3285 , RUST_C17DD4AC136A3285 , REFERENCE_C17DD4AC136A3285 , RUST_129EAA212A483021 , REFERENCE_129EAA212A483021 , NATIVE_24C9D492B2E2F259 , RUST_24C9D492B2E2F259 , REFERENCE_24C9D492B2E2F259 , NATIVE_80AB52BFBB518E16 , RUST_80AB52BFBB518E16 , REFERENCE_80AB52BFBB518E16 , NATIVE_402BED037D06A21B , RUST_402BED037D06A21B , REFERENCE_402BED037D06A21B , NATIVE_FB5932589A72108D , RUST_FB5932589A72108D , REFERENCE_FB5932589A72108D , NATIVE_038EAD5CACCD4C71 , RUST_038EAD5CACCD4C71 , REFERENCE_038EAD5CACCD4C71 , NATIVE_094A892D21DE55BF , RUST_094A892D21DE55BF , REFERENCE_094A892D21DE55BF , NATIVE_67A04FBFFCF4CDA6 , RUST_67A04FBFFCF4CDA6 , REFERENCE_67A04FBFFCF4CDA6 , NATIVE_DB3982C37BE2C2FB , RUST_DB3982C37BE2C2FB , REFERENCE_DB3982C37BE2C2FB , NATIVE_FED6C0896DBEB8A4 , RUST_FED6C0896DBEB8A4 , REFERENCE_FED6C0896DBEB8A4 , NATIVE_147BEB0B25110B20 , RUST_147BEB0B25110B20 , REFERENCE_147BEB0B25110B20 , NATIVE_BD62C5933A6D93B3 , RUST_BD62C5933A6D93B3 , REFERENCE_BD62C5933A6D93B3 , NATIVE_1C2F14BB9B1F194C , RUST_1C2F14BB9B1F194C , REFERENCE_1C2F14BB9B1F194C , NATIVE_D179E9397F849325 , RUST_D179E9397F849325 , REFERENCE_D179E9397F849325 , NATIVE_89C3F3334D25F649 , RUST_89C3F3334D25F649 , REFERENCE_89C3F3334D25F649 , NATIVE_D56DB5D82E859567 , RUST_D56DB5D82E859567 , REFERENCE_D56DB5D82E859567 , NATIVE_9952FA312DCBE950 , RUST_9952FA312DCBE950 , REFERENCE_9952FA312DCBE950 , NATIVE_6D1B6112CC9446B9 , RUST_6D1B6112CC9446B9 , REFERENCE_6D1B6112CC9446B9 , NATIVE_D833DA38C7F65A2E , RUST_D833DA38C7F65A2E , REFERENCE_D833DA38C7F65A2E , NATIVE_0D4C0358E50BAF5A , RUST_0D4C0358E50BAF5A , REFERENCE_0D4C0358E50BAF5A , NATIVE_F49E34892873CFB5 , RUST_F49E34892873CFB5 , REFERENCE_F49E34892873CFB5 , NATIVE_2BA512128D8A2755 , RUST_2BA512128D8A2755 , REFERENCE_2BA512128D8A2755 , NATIVE_260E85985B5AFC51 , RUST_260E85985B5AFC51 , REFERENCE_260E85985B5AFC51] , } , } ,);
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
