//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_unicode_anchored_002";
regexity::regex!(
    Native0,
    "^\\s*\n    v?\n    (?:\n        (?:(?P<epoch>[0-9]+)!)?                           # epoch\n        (?P<release>[0-9]+(?:\\.[0-9]+)*)                  # release segment\n        (?P<pre>                                          # pre-release\n            [-_\\.]?\n            (?P<pre_l>(a|b|c|rc|alpha|beta|pre|preview))\n            [-_\\.]?\n            (?P<pre_n>[0-9]+)?\n        )?\n        (?P<post>                                         # post release\n            (?:-(?P<post_n1>[0-9]+))\n            |\n            (?:\n                [-_\\.]?\n                (?P<post_l>post|rev|r)\n                [-_\\.]?\n                (?P<post_n2>[0-9]+)?\n            )\n        )?\n        (?P<dev>                                          # dev release\n            [-_\\.]?\n            (?P<dev_l>dev)\n            [-_\\.]?\n            (?P<dev_n>[0-9]+)?\n        )?\n    )\n    (?:\\+(?P<local>[a-z0-9]+(?:[-_\\.][a-z0-9]+)*))?       # local version\n\\s*$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^\\s*\n    v?\n    (?:\n        (?:(?P<epoch>[0-9]+)!)?                           # epoch\n        (?P<release>[0-9]+(?:\\.[0-9]+)*)                  # release segment\n        (?P<pre>                                          # pre-release\n            [-_\\.]?\n            (?P<pre_l>(a|b|c|rc|alpha|beta|pre|preview))\n            [-_\\.]?\n            (?P<pre_n>[0-9]+)?\n        )?\n        (?P<post>                                         # post release\n            (?:-(?P<post_n1>[0-9]+))\n            |\n            (?:\n                [-_\\.]?\n                (?P<post_l>post|rev|r)\n                [-_\\.]?\n                (?P<post_n2>[0-9]+)?\n            )\n        )?\n        (?P<dev>                                          # dev release\n            [-_\\.]?\n            (?P<dev_l>dev)\n            [-_\\.]?\n            (?P<dev_n>[0-9]+)?\n        )?\n    )\n    (?:\\+(?P<local>[a-z0-9]+(?:[-_\\.][a-z0-9]+)*))?       # local version\n\\s*$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(([^:/?#]+):)?(//([^/?#]*))?([^?#]*)(\\?([^#]*))?(#(.*))?",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(([^:/?#]+):)?(//([^/?#]*))?([^?#]*)(\\?([^#]*))?(#(.*))?",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^([\\w., ]+=)?\\s*[\\w\\.]+\\(.*\\)$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^([\\w., ]+=)?\\s*[\\w\\.]+\\(.*\\)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?:([a-zA-Z][a-zA-Z0-9+.-]*):)?(?://([^\\\\/?#]*))?([^?#]*)(?:\\?([^#]*))?(?:#(.*))?$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(?:([a-zA-Z][a-zA-Z0-9+.-]*):)?(?://([^\\\\/?#]*))?([^?#]*)(?:\\?([^#]*))?(?:#(.*))?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:.+[-_\\s])?pass(?:[-_\\s]?(?:word|phrase|wrd|wd)?)(?:[-_\\s].+)?$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?:.+[-_\\s])?pass(?:[-_\\s]?(?:word|phrase|wrd|wd)?)(?:[-_\\s].+)?$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:[(]\\s*)?[a-zA-Z_]\\w*(?:\\s*,\\s*[a-zA-Z_]\\w*)*(?:\\s*[)])?$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?:[(]\\s*)?[a-zA-Z_]\\w*(?:\\s*,\\s*[a-zA-Z_]\\w*)*(?:\\s*[)])?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^-?\\d+(\\.\\d+)?$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^-?\\d+(\\.\\d+)?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\w(\\-?\\w)*$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\w(\\-?\\w)*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^`(\\d+(?:-\\d+)?)`:\\s*(.*)$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^`(\\d+(?:-\\d+)?)`:\\s*(.*)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^## (\\d+\\.\\d+\\.\\d+)\\s*(\\(.*\\))?\\s*$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^## (\\d+\\.\\d+\\.\\d+)\\s*(\\(.*\\))?\\s*$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^black((?:\\s*(?:~=|==|!=|<=|>=|<|>|===)\\s*[A-Za-z0-9*+._-]+)(?:\\s*,\\s*(?:~=|==|!=|<=|>=|<|>|===)\\s*[A-Za-z0-9*+._-]+)*)\\s*$",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^black((?:\\s*(?:~=|==|!=|<=|>=|<|>|===)\\s*[A-Za-z0-9*+._-]+)(?:\\s*,\\s*(?:~=|==|!=|<=|>=|<|>|===)\\s*[A-Za-z0-9*+._-]+)*)\\s*$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^\\[\\[([^\\]|]+)(?:\\|[^\\]]+)?\\]\\]$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^\\[\\[([^\\]|]+)(?:\\|[^\\]]+)?\\]\\]$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^git version (\\d+)\\.(\\d+)(?:\\.(\\d+))?.*$",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^git version (\\d+)\\.(\\d+)(?:\\.(\\d+))?.*$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\[(.+)\\](?::[0-9]{1,5})?$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\[(.+)\\](?::[0-9]{1,5})?$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^\n    (\\d{4})              # year\n       [-\\/]?\n    (\\d\\d?)              # numerical month\n       [-\\/]?\n    (\\d\\d?)              # day\n   (?:\n         (?:\\s+|[-:Tt])  # separator before clock\n      (\\d\\d?):?(\\d\\d)    # hour:min\n      (?::?(\\d\\d(?:\\.\\d*)?))?  # optional seconds (and fractional)\n   )?                    # optional clock\n      \\s*\n   (?:\n      ([-+]?\\d\\d?:?(:?\\d\\d)?\n       |Z|z)             # timezone  (Z is \"zero meridian\", i.e. GMT)\n      \\s*\n   )?$",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^\n    (\\d{4})              # year\n       [-\\/]?\n    (\\d\\d?)              # numerical month\n       [-\\/]?\n    (\\d\\d?)              # day\n   (?:\n         (?:\\s+|[-:Tt])  # separator before clock\n      (\\d\\d?):?(\\d\\d)    # hour:min\n      (?::?(\\d\\d(?:\\.\\d*)?))?  # optional seconds (and fractional)\n   )?                    # optional clock\n      \\s*\n   (?:\n      ([-+]?\\d\\d?:?(:?\\d\\d)?\n       |Z|z)             # timezone  (Z is \"zero meridian\", i.e. GMT)\n      \\s*\n   )?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^ocd-division/(country|region):[a-z]{2}(/[^\\W\\d]+[-]?[^\\W\\d]+:[\\w.~-]+)*$",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^ocd-division/(country|region):[a-z]{2}(/[^\\W\\d]+[-]?[^\\W\\d]+:[\\w.~-]+)*$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^#!.*python[0-9.]*([ \t].*)?$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^#!.*python[0-9.]*([ \t].*)?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^ ([\\w.]+::)?            # explicit module name\n          ([\\w.]+\\.)?            # module and/or class name(s)\n          (\\w+)  \\s*             # thing name\n          (?: \\[\\s*(.*?)\\s*])?   # optional: type parameters list\n          (?: \\((.*)\\)           # optional: arguments\n           (?:\\s* -> \\s* (.*))?  #           return annotation\n          )? $                   # and nothing more\n    ",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^ ([\\w.]+::)?            # explicit module name\n          ([\\w.]+\\.)?            # module and/or class name(s)\n          (\\w+)  \\s*             # thing name\n          (?: \\[\\s*(.*?)\\s*])?   # optional: type parameters list\n          (?: \\((.*)\\)           # optional: arguments\n           (?:\\s* -> \\s* (.*))?  #           return annotation\n          )? $                   # and nothing more\n    ",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^now(\\s*(?P<sign>[-+])\\s*(?P<offset>.*?))?$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^now(\\s*(?P<sign>[-+])\\s*(?P<offset>.*?))?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^ ([\\w.]*\\.)?            # class name(s)\n          (\\w+)  \\s*             # thing name\n          (?: \\[\\s*(.*?)\\s*])?   # optional: type parameters list\n          (?: \\(\\s*(.*)\\s*\\)     # optional: arguments\n           (?:\\s* -> \\s* (.*))?  #           return annotation\n          )? $                   # and nothing more\n      ",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^ ([\\w.]*\\.)?            # class name(s)\n          (\\w+)  \\s*             # thing name\n          (?: \\[\\s*(.*?)\\s*])?   # optional: type parameters list\n          (?: \\(\\s*(.*)\\s*\\)     # optional: arguments\n           (?:\\s* -> \\s* (.*))?  #           return annotation\n          )? $                   # and nothing more\n      ",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\n    (?:([\\w.]*)\\.)?  # module names\n    (\\w+)  \\s* $     # class/final module name\n    ",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^\n    (?:([\\w.]*)\\.)?  # module names\n    (\\w+)  \\s* $     # class/final module name\n    ",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^repos?(?:itories)?(?:\\.(.+?)(?:\\.(url))?)?$",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^repos?(?:itories)?(?:\\.(.+?)(?:\\.(url))?)?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:http)s?://(?:(?:[A-Z0-9_-]+(?::[A-Z0-9_-]+)?@)?(?:(?:[A-Z0-9](?:[A-Z0-9-]{0,61}[A-Z0-9])?\\.)+(?:[A-Z]{2,6}\\.?|[A-Z0-9-]{2,}\\.?)|localhost|\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}|\\[?[A-F0-9]*:[A-F0-9:]+\\]?)(?::\\d+)?(?:/?|[/?]\\S+)?)$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:http)s?://(?:(?:[A-Z0-9_-]+(?::[A-Z0-9_-]+)?@)?(?:(?:[A-Z0-9](?:[A-Z0-9-]{0,61}[A-Z0-9])?\\.)+(?:[A-Z]{2,6}\\.?|[A-Z0-9-]{2,}\\.?)|localhost|\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}|\\[?[A-F0-9]*:[A-F0-9:]+\\]?)(?::\\d+)?(?:/?|[/?]\\S+)?)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\n    # Optional user, e.g. 'git@'\n    (\\w+@)?\n    # Server, e.g. 'github.com'.\n    ([^/:]+):\n    # The server-side path. e.g. 'user/project.git'. Must start with an\n    # alphanumeric character so as not to be confusable with a Windows paths\n    # like 'C:/foo/bar' or 'C:\\foo\\bar'.\n    (\\w[^:]*)\n    $",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\n    # Optional user, e.g. 'git@'\n    (\\w+@)?\n    # Server, e.g. 'github.com'.\n    ([^/:]+):\n    # The server-side path. e.g. 'user/project.git'. Must start with an\n    # alphanumeric character so as not to be confusable with a Windows paths\n    # like 'C:/foo/bar' or 'C:\\foo\\bar'.\n    (\\w[^:]*)\n    $",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^/(?:abs|pdf|html)/(?P<id>.+?)(?:v\\d+)?(?:\\.pdf)?$",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^/(?:abs|pdf|html)/(?P<id>.+?)(?:v\\d+)?(?:\\.pdf)?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:RESTRICT|CASCADE|SET (?:NULL|DEFAULT)(?:\\s*\\(.+\\))?|NO ACTION)$",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?:RESTRICT|CASCADE|SET (?:NULL|DEFAULT)(?:\\s*\\(.+\\))?|NO ACTION)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?m)^## (\\d+\\.\\d+\\.\\d+)(?: \\([^)]+\\))?$",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?m)^## (\\d+\\.\\d+\\.\\d+)(?: \\([^)]+\\))?$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?m)^# /// (?P<type>[a-zA-Z0-9-]+)$\\s(?P<content>(^#(| .*)$\\s)+)^# ///$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?m)^# /// (?P<type>[a-zA-Z0-9-]+)$\\s(?P<content>(^#(| .*)$\\s)+)^# ///$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\b\\d+(?:\\.\\d+)?\\s*%.*$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\b\\d+(?:\\.\\d+)?\\s*%.*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\b(\\d{4}[- ]){3}\\d{4}\\b", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\b(\\d{4}[- ]){3}\\d{4}\\b", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\b(?:\\d{1,3}\\.){3}\\d{1,3}\\b",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\b(?:\\d{1,3}\\.){3}\\d{1,3}\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\b\\w*write_register\\w*\\s*\\(\\s*(?:[^,]+,\\s*)?((?:0[xX])?[0-9a-fA-F]+)\\s*,\\s*((?:0[xX])?[0-9a-fA-F]+)\\s*\\)",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\b\\w*write_register\\w*\\s*\\(\\s*(?:[^,]+,\\s*)?((?:0[xX])?[0-9a-fA-F]+)\\s*,\\s*((?:0[xX])?[0-9a-fA-F]+)\\s*\\)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12019usize,
        id: "c786b28235d48008",
        pattern: "^\\s*\n    v?\n    (?:\n        (?:(?P<epoch>[0-9]+)!)?                           # epoch\n        (?P<release>[0-9]+(?:\\.[0-9]+)*)                  # release segment\n        (?P<pre>                                          # pre-release\n            [-_\\.]?\n            (?P<pre_l>(a|b|c|rc|alpha|beta|pre|preview))\n            [-_\\.]?\n            (?P<pre_n>[0-9]+)?\n        )?\n        (?P<post>                                         # post release\n            (?:-(?P<post_n1>[0-9]+))\n            |\n            (?:\n                [-_\\.]?\n                (?P<post_l>post|rev|r)\n                [-_\\.]?\n                (?P<post_n2>[0-9]+)?\n            )\n        )?\n        (?P<dev>                                          # dev release\n            [-_\\.]?\n            (?P<dev_l>dev)\n            [-_\\.]?\n            (?P<dev_n>[0-9]+)?\n        )?\n    )\n    (?:\\+(?P<local>[a-z0-9]+(?:[-_\\.][a-z0-9]+)*))?       # local version\n\\s*$",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_utils/_pep440.py#L286",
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
        index: 8806usize,
        id: "f8dbef4d94b1798c",
        pattern: "^(([^:/?#]+):)?(//([^/?#]*))?([^?#]*)(\\?([^#]*))?(#(.*))?",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/cachecontrol/controller.py#L34",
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
        index: 9744usize,
        id: "540a9e27fc8ec7c6",
        pattern: "^([\\w., ]+=)?\\s*[\\w\\.]+\\(.*\\)$",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_numpydoc/docscrape.py#L373",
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
        index: 15043usize,
        id: "28f72d4d8367f118",
        pattern: "^(?:([a-zA-Z][a-zA-Z0-9+.-]*):)?(?://([^\\\\/?#]*))?([^?#]*)(?:\\?([^#]*))?(?:#(.*))?$",
        engine: "Python re",
        url: "https://github.com/ndg63276/alexa-sky-hd/blob/cc657a9199ea2191d6ec320a36798f556eae2306/urllib3/util/url.py#L19",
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
        index: 9060usize,
        id: "c1b5189f74e0d918",
        pattern: "^(?:.+[-_\\s])?pass(?:[-_\\s]?(?:word|phrase|wrd|wd)?)(?:[-_\\s].+)?$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/basic.py#L165",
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
        index: 15030usize,
        id: "22c6a74140ec1e66",
        pattern: "^(?:[(]\\s*)?[a-zA-Z_]\\w*(?:\\s*,\\s*[a-zA-Z_]\\w*)*(?:\\s*[)])?$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L123",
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
        index: 15553usize,
        id: "74d0404d8674e217",
        pattern: "^-?\\d+(\\.\\d+)?$",
        engine: "Python re",
        url: "https://github.com/Barca88/Leonardo/blob/445231ad0a51a62ecff85f2b0e41435eef74ba01/backend/venv/Lib/site-packages/jinja2/tests.py#L13",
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
        index: 12297usize,
        id: "9cfb0fc4bd0270f2",
        pattern: "^\\w(\\-?\\w)*$",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/extension/application.py#L38",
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
        index: 15480usize,
        id: "cf55c54f0187a59a",
        pattern: "^`(\\d+(?:-\\d+)?)`:\\s*(.*)$",
        engine: "Python re",
        url: "https://github.com/nanase/claude-skills/blob/0d752060e7f7b2a3a792494088bdb4ad04a69a06/plugins/flow/skills/pr-review-loop/scripts/pr_findings.py#L16",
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
        index: 8662usize,
        id: "6e9188c2d2a88aaa",
        pattern: "^## (\\d+\\.\\d+\\.\\d+)\\s*(\\(.*\\))?\\s*$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/add_latest_release_date.py#L8",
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
        index: 12399usize,
        id: "a163da97c0a0aaa5",
        pattern: "^black((?:\\s*(?:~=|==|!=|<=|>=|<|>|===)\\s*[A-Za-z0-9*+._-]+)(?:\\s*,\\s*(?:~=|==|!=|<=|>=|<|>|===)\\s*[A-Za-z0-9*+._-]+)*)\\s*$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/action/main.py#L20",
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
        index: 15607usize,
        id: "84abcc1c01b4164f",
        pattern: "^\\[\\[([^\\]|]+)(?:\\|[^\\]]+)?\\]\\]$",
        engine: "Python re",
        url: "https://github.com/itoh-shun/rig/blob/9e764c9d0c979542541b47a5b8d17fa29d66b919/rig_workbench/orchestrate/providers.py#L1468",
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
        index: 12533usize,
        id: "bbe7ec777c6a21aa",
        pattern: "^git version (\\d+)\\.(\\d+)(?:\\.(\\d+))?.*$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/vcs/git.py#L31",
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
        index: 11881usize,
        id: "521c1bc0b5ecd90a",
        pattern: "^\\[(.+)\\](?::[0-9]{1,5})?$",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/core/validators.py#L180",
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
        index: 8570usize,
        id: "fecdd10a14cbda86",
        pattern: "^\n    (\\d{4})              # year\n       [-\\/]?\n    (\\d\\d?)              # numerical month\n       [-\\/]?\n    (\\d\\d?)              # day\n   (?:\n         (?:\\s+|[-:Tt])  # separator before clock\n      (\\d\\d?):?(\\d\\d)    # hour:min\n      (?::?(\\d\\d(?:\\.\\d*)?))?  # optional seconds (and fractional)\n   )?                    # optional clock\n      \\s*\n   (?:\n      ([-+]?\\d\\d?:?(:?\\d\\d)?\n       |Z|z)             # timezone  (Z is \"zero meridian\", i.e. GMT)\n      \\s*\n   )?$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L289",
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
        index: 15005usize,
        id: "e585506ca52bca14",
        pattern: "^ocd-division/(country|region):[a-z]{2}(/[^\\W\\d]+[-]?[^\\W\\d]+:[\\w.~-]+)*$",
        engine: "Python re",
        url: "https://github.com/opencivicdata/ocd-division-ids/blob/a52719a15852fc8c8418194016c16657591930ad/scripts/compile.py#L21",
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
        index: 15381usize,
        id: "83ec37bc574b88ec",
        pattern: "^#!.*python[0-9.]*([ \t].*)?$",
        engine: "Python re",
        url: "https://github.com/samridhiwadhwa8/ai-assistant/blob/676501191b16c1b73d2cf8f13aa531dc1c878b22/chatbot/Lib/site-packages/setuptools/_distutils/command/build_scripts.py#L15",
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
        index: 8580usize,
        id: "4f89969a97e7bdb7",
        pattern: "^ ([\\w.]+::)?            # explicit module name\n          ([\\w.]+\\.)?            # module and/or class name(s)\n          (\\w+)  \\s*             # thing name\n          (?: \\[\\s*(.*?)\\s*])?   # optional: type parameters list\n          (?: \\((.*)\\)           # optional: arguments\n           (?:\\s* -> \\s* (.*))?  #           return annotation\n          )? $                   # and nothing more\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autodoc/_legacy_class_based/_documenters.py#L64",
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
        index: 14937usize,
        id: "9f56e45b86694bf0",
        pattern: "^now(\\s*(?P<sign>[-+])\\s*(?P<offset>.*?))?$",
        engine: "Python re",
        url: "https://github.com/AppDaemon/appdaemon/blob/b8b06ba7e39b19674c49c2e0d196f10f422a107c/appdaemon/utils/parse.py#L86",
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
        index: 8579usize,
        id: "d01ba750ff180511",
        pattern: "^ ([\\w.]*\\.)?            # class name(s)\n          (\\w+)  \\s*             # thing name\n          (?: \\[\\s*(.*?)\\s*])?   # optional: type parameters list\n          (?: \\(\\s*(.*)\\s*\\)     # optional: arguments\n           (?:\\s* -> \\s* (.*))?  #           return annotation\n          )? $                   # and nothing more\n      ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/python/_object.py#L41",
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
        index: 8568usize,
        id: "af6bab039bfdfa42",
        pattern: "^\n    (?:([\\w.]*)\\.)?  # module names\n    (\\w+)  \\s* $     # class/final module name\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/inheritance_diagram.py#L69",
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
        index: 12828usize,
        id: "c8d451158b611680",
        pattern: "^repos?(?:itories)?(?:\\.(.+?)(?:\\.(url))?)?$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/commands/config.py#L191",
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
        index: 15020usize,
        id: "f7b4b42ef2562c57",
        pattern: "^(?:http)s?://(?:(?:[A-Z0-9_-]+(?::[A-Z0-9_-]+)?@)?(?:(?:[A-Z0-9](?:[A-Z0-9-]{0,61}[A-Z0-9])?\\.)+(?:[A-Z]{2,6}\\.?|[A-Z0-9-]{2,}\\.?)|localhost|\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}|\\[?[A-F0-9]*:[A-F0-9:]+\\]?)(?::\\d+)?(?:/?|[/?]\\S+)?)$",
        engine: "Python re",
        url: "https://github.com/HG-ha/ICP_Query/blob/c68e427b34c6cdfa40de29b0ba1dcf973cd2e1ca/src/python/utils.py#L17",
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
        index: 8567usize,
        id: "7118939561d8897a",
        pattern: "^\n    # Optional user, e.g. 'git@'\n    (\\w+@)?\n    # Server, e.g. 'github.com'.\n    ([^/:]+):\n    # The server-side path. e.g. 'user/project.git'. Must start with an\n    # alphanumeric character so as not to be confusable with a Windows paths\n    # like 'C:/foo/bar' or 'C:\\foo\\bar'.\n    (\\w[^:]*)\n    $",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/vcs/git.py#L42",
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
        index: 15126usize,
        id: "1b1e752eb3500196",
        pattern: "^/(?:abs|pdf|html)/(?P<id>.+?)(?:v\\d+)?(?:\\.pdf)?$",
        engine: "Python re",
        url: "https://github.com/srivanik8/paper-trail/blob/74f88ed978d42e22e374703004688d1cb77ff00e/src/papertrail/ids.py#L61",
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
        index: 9114usize,
        id: "db0c469e6e73deec",
        pattern: "^(?:RESTRICT|CASCADE|SET (?:NULL|DEFAULT)(?:\\s*\\(.+\\))?|NO ACTION)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L2749",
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
        index: 1658usize,
        id: "e0de1391d6bf6a0e",
        pattern: "(?m)^## (\\d+\\.\\d+\\.\\d+)(?: \\([^)]+\\))?$",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/prepare_release.py#L11",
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
        index: 1657usize,
        id: "3a0a52088ec6c5d1",
        pattern: "(?m)^# /// (?P<type>[a-zA-Z0-9-]+)$\\s(?P<content>(^#(| .*)$\\s)+)^# ///$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/req/pep723.py#L22",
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
        index: 15467usize,
        id: "d3d881c7c9b7c3ec",
        pattern: "\\b\\d+(?:\\.\\d+)?\\s*%.*$",
        engine: "Python re",
        url: "https://github.com/batazor/autopilot/blob/3357c1042b76753c66672a4f21555fec34575e95/src/ocr/client.py#L49",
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
        index: 15578usize,
        id: "3570179ac4a3c75e",
        pattern: "\\b(\\d{4}[- ]){3}\\d{4}\\b",
        engine: "Python re",
        url: "https://github.com/Do-Phan/local-ai-assistant-personal/blob/f74434f7f259119c2e86a8d830c890114720d3e6/backend/rag/preprocessor.py#L110",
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
        index: 15598usize,
        id: "f352e5dce0ce417c",
        pattern: "\\b(?:\\d{1,3}\\.){3}\\d{1,3}\\b",
        engine: "Python re",
        url: "https://github.com/aliakarma/trustguard/blob/8969406685e7db00fcafac9ac8d284704a099b78/trustguard/baselines/inputs.py#L53",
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
        index: 14962usize,
        id: "601547b8aeb3174d",
        pattern: "\\b\\w*write_register\\w*\\s*\\(\\s*(?:[^,]+,\\s*)?((?:0[xX])?[0-9a-fA-F]+)\\s*,\\s*((?:0[xX])?[0-9a-fA-F]+)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_diff.py#L32",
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
    fn setup_native_c786b28235d48008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C786B28235D48008,
        GROUP_NAME,
        "count_python_s_v_p_epoch_c786b28235d48008"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c786b28235d48008)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c786b28235d48008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c786b28235d48008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c786b28235d48008)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c786b28235d48008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c786b28235d48008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c786b28235d48008)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c786b28235d48008)]
    #[bench::space_run(args = (8usize), setup = setup_native_c786b28235d48008)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c786b28235d48008)]
    #[bench::alternating(args = (10usize), setup = setup_native_c786b28235d48008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c786b28235d48008)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c786b28235d48008)]
    fn native_c786b28235d48008(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c786b28235d48008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c786b28235d48008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C786B28235D48008,
        GROUP_NAME,
        "count_rust_s_v_p_epoch_c786b28235d48008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c786b28235d48008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c786b28235d48008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c786b28235d48008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c786b28235d48008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c786b28235d48008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c786b28235d48008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c786b28235d48008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c786b28235d48008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c786b28235d48008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c786b28235d48008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c786b28235d48008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c786b28235d48008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c786b28235d48008)]
    fn rust_c786b28235d48008(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c786b28235d48008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c786b28235d48008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C786B28235D48008,
        GROUP_NAME,
        "count_rust_s_v_p_epoch_c786b28235d48008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c786b28235d48008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c786b28235d48008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c786b28235d48008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c786b28235d48008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c786b28235d48008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c786b28235d48008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c786b28235d48008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c786b28235d48008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c786b28235d48008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c786b28235d48008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c786b28235d48008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c786b28235d48008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c786b28235d48008)]
    fn reference_c786b28235d48008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c786b28235d48008"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8dbef4d94b1798c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8DBEF4D94B1798C,
        GROUP_NAME,
        "count_python_pattern_f8dbef4d94b1798c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8dbef4d94b1798c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8dbef4d94b1798c)]
    fn native_f8dbef4d94b1798c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8dbef4d94b1798c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8dbef4d94b1798c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8DBEF4D94B1798C,
        GROUP_NAME,
        "count_rust_pattern_f8dbef4d94b1798c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8dbef4d94b1798c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8dbef4d94b1798c)]
    fn rust_f8dbef4d94b1798c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8dbef4d94b1798c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8dbef4d94b1798c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8DBEF4D94B1798C,
        GROUP_NAME,
        "count_rust_pattern_f8dbef4d94b1798c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8dbef4d94b1798c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8dbef4d94b1798c)]
    fn reference_f8dbef4d94b1798c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8dbef4d94b1798c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_540a9e27fc8ec7c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_540A9E27FC8EC7C6,
        GROUP_NAME,
        "count_python_w_s_w_540a9e27fc8ec7c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_540a9e27fc8ec7c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_540a9e27fc8ec7c6)]
    fn native_540a9e27fc8ec7c6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_540a9e27fc8ec7c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_540a9e27fc8ec7c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_540A9E27FC8EC7C6, GROUP_NAME, "count_rust_w_s_w_540a9e27fc8ec7c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_540a9e27fc8ec7c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_540a9e27fc8ec7c6)]
    fn rust_540a9e27fc8ec7c6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_540a9e27fc8ec7c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_540a9e27fc8ec7c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_540A9E27FC8EC7C6,
        GROUP_NAME,
        "count_rust_w_s_w_540a9e27fc8ec7c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_540a9e27fc8ec7c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_540a9e27fc8ec7c6)]
    fn reference_540a9e27fc8ec7c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_540a9e27fc8ec7c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28f72d4d8367f118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28F72D4D8367F118,
        GROUP_NAME,
        "count_python_a_za_z_a_28f72d4d8367f118"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::space_run(args = (8usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::alternating(args = (10usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28f72d4d8367f118)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28f72d4d8367f118)]
    fn native_28f72d4d8367f118(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28f72d4d8367f118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28f72d4d8367f118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28F72D4D8367F118,
        GROUP_NAME,
        "count_rust_a_za_z_a_28f72d4d8367f118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28f72d4d8367f118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28f72d4d8367f118)]
    fn rust_28f72d4d8367f118(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28f72d4d8367f118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28f72d4d8367f118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28F72D4D8367F118,
        GROUP_NAME,
        "count_rust_a_za_z_a_28f72d4d8367f118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28f72d4d8367f118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28f72d4d8367f118)]
    fn reference_28f72d4d8367f118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28f72d4d8367f118"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1b5189f74e0d918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1B5189F74E0D918,
        GROUP_NAME,
        "count_python_s_pass_s_word_c1b5189f74e0d918"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1b5189f74e0d918)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1b5189f74e0d918)]
    fn native_c1b5189f74e0d918(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1b5189f74e0d918"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1b5189f74e0d918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1B5189F74E0D918,
        GROUP_NAME,
        "count_rust_s_pass_s_word_c1b5189f74e0d918"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1b5189f74e0d918)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1b5189f74e0d918)]
    fn rust_c1b5189f74e0d918(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1b5189f74e0d918"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1b5189f74e0d918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1B5189F74E0D918,
        GROUP_NAME,
        "count_rust_s_pass_s_word_c1b5189f74e0d918"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1b5189f74e0d918)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1b5189f74e0d918)]
    fn reference_c1b5189f74e0d918(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1b5189f74e0d918"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22c6a74140ec1e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22C6A74140EC1E66,
        GROUP_NAME,
        "count_python_s_a_za_z_22c6a74140ec1e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::space_run(args = (8usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::alternating(args = (10usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22c6a74140ec1e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22c6a74140ec1e66)]
    fn native_22c6a74140ec1e66(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22c6a74140ec1e66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22c6a74140ec1e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22C6A74140EC1E66,
        GROUP_NAME,
        "count_rust_s_a_za_z_22c6a74140ec1e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22c6a74140ec1e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22c6a74140ec1e66)]
    fn rust_22c6a74140ec1e66(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22c6a74140ec1e66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22c6a74140ec1e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22C6A74140EC1E66,
        GROUP_NAME,
        "count_rust_s_a_za_z_22c6a74140ec1e66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22c6a74140ec1e66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22c6a74140ec1e66)]
    fn reference_22c6a74140ec1e66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22c6a74140ec1e66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74d0404d8674e217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74D0404D8674E217,
        GROUP_NAME,
        "count_python_d_d_74d0404d8674e217"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74d0404d8674e217)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74d0404d8674e217)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74d0404d8674e217)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74d0404d8674e217)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74d0404d8674e217)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74d0404d8674e217)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74d0404d8674e217)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74d0404d8674e217)]
    #[bench::space_run(args = (8usize), setup = setup_native_74d0404d8674e217)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74d0404d8674e217)]
    #[bench::alternating(args = (10usize), setup = setup_native_74d0404d8674e217)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74d0404d8674e217)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74d0404d8674e217)]
    fn native_74d0404d8674e217(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74d0404d8674e217"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74d0404d8674e217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_74D0404D8674E217, GROUP_NAME, "count_rust_d_d_74d0404d8674e217")]
    #[bench::empty(args = (0usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74d0404d8674e217)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74d0404d8674e217)]
    fn rust_74d0404d8674e217(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74d0404d8674e217"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74d0404d8674e217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74D0404D8674E217,
        GROUP_NAME,
        "count_rust_d_d_74d0404d8674e217"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74d0404d8674e217)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74d0404d8674e217)]
    fn reference_74d0404d8674e217(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74d0404d8674e217"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cfb0fc4bd0270f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CFB0FC4BD0270F2,
        GROUP_NAME,
        "count_python_w_w_9cfb0fc4bd0270f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cfb0fc4bd0270f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cfb0fc4bd0270f2)]
    fn native_9cfb0fc4bd0270f2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cfb0fc4bd0270f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cfb0fc4bd0270f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9CFB0FC4BD0270F2, GROUP_NAME, "count_rust_w_w_9cfb0fc4bd0270f2")]
    #[bench::empty(args = (0usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cfb0fc4bd0270f2)]
    fn rust_9cfb0fc4bd0270f2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cfb0fc4bd0270f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cfb0fc4bd0270f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CFB0FC4BD0270F2,
        GROUP_NAME,
        "count_rust_w_w_9cfb0fc4bd0270f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cfb0fc4bd0270f2)]
    fn reference_9cfb0fc4bd0270f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cfb0fc4bd0270f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf55c54f0187a59a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF55C54F0187A59A,
        GROUP_NAME,
        "count_python_d_d_s_cf55c54f0187a59a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf55c54f0187a59a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf55c54f0187a59a)]
    fn native_cf55c54f0187a59a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf55c54f0187a59a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf55c54f0187a59a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF55C54F0187A59A, GROUP_NAME, "count_rust_d_d_s_cf55c54f0187a59a")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf55c54f0187a59a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf55c54f0187a59a)]
    fn rust_cf55c54f0187a59a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf55c54f0187a59a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf55c54f0187a59a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF55C54F0187A59A,
        GROUP_NAME,
        "count_rust_d_d_s_cf55c54f0187a59a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf55c54f0187a59a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf55c54f0187a59a)]
    fn reference_cf55c54f0187a59a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf55c54f0187a59a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e9188c2d2a88aaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E9188C2D2A88AAA,
        GROUP_NAME,
        "count_python_d_d_d_s_6e9188c2d2a88aaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e9188c2d2a88aaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e9188c2d2a88aaa)]
    fn native_6e9188c2d2a88aaa(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e9188c2d2a88aaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e9188c2d2a88aaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E9188C2D2A88AAA,
        GROUP_NAME,
        "count_rust_d_d_d_s_6e9188c2d2a88aaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e9188c2d2a88aaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e9188c2d2a88aaa)]
    fn rust_6e9188c2d2a88aaa(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e9188c2d2a88aaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e9188c2d2a88aaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E9188C2D2A88AAA,
        GROUP_NAME,
        "count_rust_d_d_d_s_6e9188c2d2a88aaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e9188c2d2a88aaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e9188c2d2a88aaa)]
    fn reference_6e9188c2d2a88aaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e9188c2d2a88aaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a163da97c0a0aaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A163DA97C0A0AAA5,
        GROUP_NAME,
        "count_python_black_s_s_a_a163da97c0a0aaa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a163da97c0a0aaa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a163da97c0a0aaa5)]
    fn native_a163da97c0a0aaa5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a163da97c0a0aaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a163da97c0a0aaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A163DA97C0A0AAA5,
        GROUP_NAME,
        "count_rust_black_s_s_a_a163da97c0a0aaa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a163da97c0a0aaa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a163da97c0a0aaa5)]
    fn rust_a163da97c0a0aaa5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a163da97c0a0aaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a163da97c0a0aaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A163DA97C0A0AAA5,
        GROUP_NAME,
        "count_rust_black_s_s_a_a163da97c0a0aaa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a163da97c0a0aaa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a163da97c0a0aaa5)]
    fn reference_a163da97c0a0aaa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a163da97c0a0aaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84abcc1c01b4164f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84ABCC1C01B4164F,
        GROUP_NAME,
        "count_python_pattern_84abcc1c01b4164f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::space_run(args = (8usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::alternating(args = (10usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84abcc1c01b4164f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84abcc1c01b4164f)]
    fn native_84abcc1c01b4164f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84abcc1c01b4164f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84abcc1c01b4164f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84ABCC1C01B4164F,
        GROUP_NAME,
        "count_rust_pattern_84abcc1c01b4164f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84abcc1c01b4164f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84abcc1c01b4164f)]
    fn rust_84abcc1c01b4164f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84abcc1c01b4164f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84abcc1c01b4164f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84ABCC1C01B4164F,
        GROUP_NAME,
        "count_rust_pattern_84abcc1c01b4164f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84abcc1c01b4164f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84abcc1c01b4164f)]
    fn reference_84abcc1c01b4164f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84abcc1c01b4164f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbe7ec777c6a21aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBE7EC777C6A21AA,
        GROUP_NAME,
        "count_python_git_version_d_d_bbe7ec777c6a21aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbe7ec777c6a21aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbe7ec777c6a21aa)]
    fn native_bbe7ec777c6a21aa(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbe7ec777c6a21aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbe7ec777c6a21aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBE7EC777C6A21AA,
        GROUP_NAME,
        "count_rust_git_version_d_d_bbe7ec777c6a21aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbe7ec777c6a21aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbe7ec777c6a21aa)]
    fn rust_bbe7ec777c6a21aa(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbe7ec777c6a21aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbe7ec777c6a21aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBE7EC777C6A21AA,
        GROUP_NAME,
        "count_rust_git_version_d_d_bbe7ec777c6a21aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbe7ec777c6a21aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbe7ec777c6a21aa)]
    fn reference_bbe7ec777c6a21aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbe7ec777c6a21aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_521c1bc0b5ecd90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_521C1BC0B5ECD90A,
        GROUP_NAME,
        "count_python_0_9_1_5_521c1bc0b5ecd90a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::space_run(args = (8usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::alternating(args = (10usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_521c1bc0b5ecd90a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_521c1bc0b5ecd90a)]
    fn native_521c1bc0b5ecd90a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_521c1bc0b5ecd90a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_521c1bc0b5ecd90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_521C1BC0B5ECD90A,
        GROUP_NAME,
        "count_rust_0_9_1_5_521c1bc0b5ecd90a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_521c1bc0b5ecd90a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_521c1bc0b5ecd90a)]
    fn rust_521c1bc0b5ecd90a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_521c1bc0b5ecd90a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_521c1bc0b5ecd90a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_521C1BC0B5ECD90A,
        GROUP_NAME,
        "count_rust_0_9_1_5_521c1bc0b5ecd90a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_521c1bc0b5ecd90a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_521c1bc0b5ecd90a)]
    fn reference_521c1bc0b5ecd90a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_521c1bc0b5ecd90a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fecdd10a14cbda86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FECDD10A14CBDA86,
        GROUP_NAME,
        "count_python_d_4_year_d_fecdd10a14cbda86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::space_run(args = (8usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::alternating(args = (10usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fecdd10a14cbda86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fecdd10a14cbda86)]
    fn native_fecdd10a14cbda86(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fecdd10a14cbda86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fecdd10a14cbda86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FECDD10A14CBDA86,
        GROUP_NAME,
        "count_rust_d_4_year_d_fecdd10a14cbda86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fecdd10a14cbda86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fecdd10a14cbda86)]
    fn rust_fecdd10a14cbda86(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fecdd10a14cbda86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fecdd10a14cbda86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FECDD10A14CBDA86,
        GROUP_NAME,
        "count_rust_d_4_year_d_fecdd10a14cbda86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fecdd10a14cbda86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fecdd10a14cbda86)]
    fn reference_fecdd10a14cbda86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fecdd10a14cbda86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e585506ca52bca14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E585506CA52BCA14,
        GROUP_NAME,
        "count_python_ocd_division_country_region_e585506ca52bca14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e585506ca52bca14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e585506ca52bca14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e585506ca52bca14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e585506ca52bca14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e585506ca52bca14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e585506ca52bca14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e585506ca52bca14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e585506ca52bca14)]
    #[bench::space_run(args = (8usize), setup = setup_native_e585506ca52bca14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e585506ca52bca14)]
    #[bench::alternating(args = (10usize), setup = setup_native_e585506ca52bca14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e585506ca52bca14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e585506ca52bca14)]
    fn native_e585506ca52bca14(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e585506ca52bca14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e585506ca52bca14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E585506CA52BCA14,
        GROUP_NAME,
        "count_rust_ocd_division_country_region_e585506ca52bca14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e585506ca52bca14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e585506ca52bca14)]
    fn rust_e585506ca52bca14(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e585506ca52bca14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e585506ca52bca14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E585506CA52BCA14,
        GROUP_NAME,
        "count_rust_ocd_division_country_region_e585506ca52bca14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e585506ca52bca14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e585506ca52bca14)]
    fn reference_e585506ca52bca14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e585506ca52bca14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83ec37bc574b88ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83EC37BC574B88EC,
        GROUP_NAME,
        "count_python_python_0_9_83ec37bc574b88ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83ec37bc574b88ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83ec37bc574b88ec)]
    fn native_83ec37bc574b88ec(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83ec37bc574b88ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83ec37bc574b88ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83EC37BC574B88EC,
        GROUP_NAME,
        "count_rust_python_0_9_83ec37bc574b88ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83ec37bc574b88ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83ec37bc574b88ec)]
    fn rust_83ec37bc574b88ec(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83ec37bc574b88ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83ec37bc574b88ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83EC37BC574B88EC,
        GROUP_NAME,
        "count_rust_python_0_9_83ec37bc574b88ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83ec37bc574b88ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83ec37bc574b88ec)]
    fn reference_83ec37bc574b88ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83ec37bc574b88ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f89969a97e7bdb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F89969A97E7BDB7,
        GROUP_NAME,
        "count_python_w_explicit_module_name_4f89969a97e7bdb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f89969a97e7bdb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f89969a97e7bdb7)]
    fn native_4f89969a97e7bdb7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f89969a97e7bdb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f89969a97e7bdb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F89969A97E7BDB7,
        GROUP_NAME,
        "count_rust_w_explicit_module_name_4f89969a97e7bdb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f89969a97e7bdb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f89969a97e7bdb7)]
    fn rust_4f89969a97e7bdb7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f89969a97e7bdb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f89969a97e7bdb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F89969A97E7BDB7,
        GROUP_NAME,
        "count_rust_w_explicit_module_name_4f89969a97e7bdb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f89969a97e7bdb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f89969a97e7bdb7)]
    fn reference_4f89969a97e7bdb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f89969a97e7bdb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f56e45b86694bf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F56E45B86694BF0,
        GROUP_NAME,
        "count_python_now_s_p_sign_9f56e45b86694bf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f56e45b86694bf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f56e45b86694bf0)]
    fn native_9f56e45b86694bf0(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f56e45b86694bf0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f56e45b86694bf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F56E45B86694BF0,
        GROUP_NAME,
        "count_rust_now_s_p_sign_9f56e45b86694bf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f56e45b86694bf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f56e45b86694bf0)]
    fn rust_9f56e45b86694bf0(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f56e45b86694bf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f56e45b86694bf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F56E45B86694BF0,
        GROUP_NAME,
        "count_rust_now_s_p_sign_9f56e45b86694bf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f56e45b86694bf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f56e45b86694bf0)]
    fn reference_9f56e45b86694bf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f56e45b86694bf0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d01ba750ff180511(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D01BA750FF180511,
        GROUP_NAME,
        "count_python_w_class_name_s_d01ba750ff180511"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d01ba750ff180511)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d01ba750ff180511)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d01ba750ff180511)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d01ba750ff180511)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d01ba750ff180511)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d01ba750ff180511)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d01ba750ff180511)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d01ba750ff180511)]
    #[bench::space_run(args = (8usize), setup = setup_native_d01ba750ff180511)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d01ba750ff180511)]
    #[bench::alternating(args = (10usize), setup = setup_native_d01ba750ff180511)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d01ba750ff180511)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d01ba750ff180511)]
    fn native_d01ba750ff180511(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d01ba750ff180511"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d01ba750ff180511(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D01BA750FF180511,
        GROUP_NAME,
        "count_rust_w_class_name_s_d01ba750ff180511"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d01ba750ff180511)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d01ba750ff180511)]
    fn rust_d01ba750ff180511(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d01ba750ff180511"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d01ba750ff180511(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D01BA750FF180511,
        GROUP_NAME,
        "count_rust_w_class_name_s_d01ba750ff180511"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d01ba750ff180511)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d01ba750ff180511)]
    fn reference_d01ba750ff180511(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d01ba750ff180511"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af6bab039bfdfa42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF6BAB039BFDFA42,
        GROUP_NAME,
        "count_python_w_module_names_w_af6bab039bfdfa42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::space_run(args = (8usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::alternating(args = (10usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af6bab039bfdfa42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af6bab039bfdfa42)]
    fn native_af6bab039bfdfa42(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af6bab039bfdfa42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af6bab039bfdfa42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF6BAB039BFDFA42,
        GROUP_NAME,
        "count_rust_w_module_names_w_af6bab039bfdfa42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af6bab039bfdfa42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af6bab039bfdfa42)]
    fn rust_af6bab039bfdfa42(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af6bab039bfdfa42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af6bab039bfdfa42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF6BAB039BFDFA42,
        GROUP_NAME,
        "count_rust_w_module_names_w_af6bab039bfdfa42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af6bab039bfdfa42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af6bab039bfdfa42)]
    fn reference_af6bab039bfdfa42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af6bab039bfdfa42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8d451158b611680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8D451158B611680,
        GROUP_NAME,
        "count_python_repos_itories_url_c8d451158b611680"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8d451158b611680)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8d451158b611680)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8d451158b611680)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8d451158b611680)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8d451158b611680)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8d451158b611680)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8d451158b611680)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8d451158b611680)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8d451158b611680)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8d451158b611680)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8d451158b611680)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8d451158b611680)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8d451158b611680)]
    fn native_c8d451158b611680(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8d451158b611680"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8d451158b611680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8D451158B611680,
        GROUP_NAME,
        "count_rust_repos_itories_url_c8d451158b611680"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8d451158b611680)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8d451158b611680)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8d451158b611680)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8d451158b611680)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8d451158b611680)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8d451158b611680)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8d451158b611680)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8d451158b611680)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8d451158b611680)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8d451158b611680)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8d451158b611680)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8d451158b611680)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8d451158b611680)]
    fn rust_c8d451158b611680(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8d451158b611680"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8d451158b611680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8D451158B611680,
        GROUP_NAME,
        "count_rust_repos_itories_url_c8d451158b611680"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8d451158b611680)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8d451158b611680)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8d451158b611680)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8d451158b611680)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8d451158b611680)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8d451158b611680)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8d451158b611680)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8d451158b611680)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8d451158b611680)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8d451158b611680)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8d451158b611680)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8d451158b611680)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8d451158b611680)]
    fn reference_c8d451158b611680(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8d451158b611680"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7b4b42ef2562c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7B4B42EF2562C57,
        GROUP_NAME,
        "count_python_http_s_a_z0_f7b4b42ef2562c57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7b4b42ef2562c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7b4b42ef2562c57)]
    fn native_f7b4b42ef2562c57(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7b4b42ef2562c57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7b4b42ef2562c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7B4B42EF2562C57,
        GROUP_NAME,
        "count_rust_http_s_a_z0_f7b4b42ef2562c57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7b4b42ef2562c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7b4b42ef2562c57)]
    fn rust_f7b4b42ef2562c57(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7b4b42ef2562c57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7b4b42ef2562c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7B4B42EF2562C57,
        GROUP_NAME,
        "count_rust_http_s_a_z0_f7b4b42ef2562c57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7b4b42ef2562c57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7b4b42ef2562c57)]
    fn reference_f7b4b42ef2562c57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7b4b42ef2562c57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7118939561d8897a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7118939561D8897A,
        GROUP_NAME,
        "count_python_optional_user_e_g_7118939561d8897a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7118939561d8897a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7118939561d8897a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7118939561d8897a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7118939561d8897a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7118939561d8897a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7118939561d8897a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7118939561d8897a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7118939561d8897a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7118939561d8897a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7118939561d8897a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7118939561d8897a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7118939561d8897a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7118939561d8897a)]
    fn native_7118939561d8897a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7118939561d8897a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7118939561d8897a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7118939561D8897A,
        GROUP_NAME,
        "count_rust_optional_user_e_g_7118939561d8897a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7118939561d8897a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7118939561d8897a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7118939561d8897a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7118939561d8897a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7118939561d8897a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7118939561d8897a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7118939561d8897a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7118939561d8897a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7118939561d8897a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7118939561d8897a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7118939561d8897a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7118939561d8897a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7118939561d8897a)]
    fn rust_7118939561d8897a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7118939561d8897a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7118939561d8897a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7118939561D8897A,
        GROUP_NAME,
        "count_rust_optional_user_e_g_7118939561d8897a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7118939561d8897a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7118939561d8897a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7118939561d8897a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7118939561d8897a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7118939561d8897a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7118939561d8897a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7118939561d8897a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7118939561d8897a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7118939561d8897a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7118939561d8897a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7118939561d8897a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7118939561d8897a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7118939561d8897a)]
    fn reference_7118939561d8897a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7118939561d8897a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b1e752eb3500196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B1E752EB3500196,
        GROUP_NAME,
        "count_python_abs_pdf_html_p_1b1e752eb3500196"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b1e752eb3500196)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b1e752eb3500196)]
    fn native_1b1e752eb3500196(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b1e752eb3500196"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b1e752eb3500196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B1E752EB3500196,
        GROUP_NAME,
        "count_rust_abs_pdf_html_p_1b1e752eb3500196"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b1e752eb3500196)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b1e752eb3500196)]
    fn rust_1b1e752eb3500196(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b1e752eb3500196"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b1e752eb3500196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B1E752EB3500196,
        GROUP_NAME,
        "count_rust_abs_pdf_html_p_1b1e752eb3500196"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b1e752eb3500196)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b1e752eb3500196)]
    fn reference_1b1e752eb3500196(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b1e752eb3500196"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db0c469e6e73deec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB0C469E6E73DEEC,
        GROUP_NAME,
        "count_python_restrict_cascade_set_null_db0c469e6e73deec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::space_run(args = (8usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::alternating(args = (10usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db0c469e6e73deec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db0c469e6e73deec)]
    fn native_db0c469e6e73deec(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db0c469e6e73deec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db0c469e6e73deec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB0C469E6E73DEEC,
        GROUP_NAME,
        "count_rust_restrict_cascade_set_null_db0c469e6e73deec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db0c469e6e73deec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db0c469e6e73deec)]
    fn rust_db0c469e6e73deec(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db0c469e6e73deec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db0c469e6e73deec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB0C469E6E73DEEC,
        GROUP_NAME,
        "count_rust_restrict_cascade_set_null_db0c469e6e73deec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db0c469e6e73deec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db0c469e6e73deec)]
    fn reference_db0c469e6e73deec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db0c469e6e73deec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0de1391d6bf6a0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0DE1391D6BF6A0E,
        GROUP_NAME,
        "count_python_m_d_d_d_e0de1391d6bf6a0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0de1391d6bf6a0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0de1391d6bf6a0e)]
    fn native_e0de1391d6bf6a0e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0de1391d6bf6a0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0de1391d6bf6a0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0DE1391D6BF6A0E,
        GROUP_NAME,
        "count_rust_m_d_d_d_e0de1391d6bf6a0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0de1391d6bf6a0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0de1391d6bf6a0e)]
    fn rust_e0de1391d6bf6a0e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0de1391d6bf6a0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0de1391d6bf6a0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0DE1391D6BF6A0E,
        GROUP_NAME,
        "count_rust_m_d_d_d_e0de1391d6bf6a0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0de1391d6bf6a0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0de1391d6bf6a0e)]
    fn reference_e0de1391d6bf6a0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0de1391d6bf6a0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a0a52088ec6c5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A0A52088EC6C5D1,
        GROUP_NAME,
        "count_python_m_p_type_a_3a0a52088ec6c5d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a0a52088ec6c5d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a0a52088ec6c5d1)]
    fn native_3a0a52088ec6c5d1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a0a52088ec6c5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a0a52088ec6c5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A0A52088EC6C5D1,
        GROUP_NAME,
        "count_rust_m_p_type_a_3a0a52088ec6c5d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a0a52088ec6c5d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a0a52088ec6c5d1)]
    fn rust_3a0a52088ec6c5d1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a0a52088ec6c5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a0a52088ec6c5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A0A52088EC6C5D1,
        GROUP_NAME,
        "count_rust_m_p_type_a_3a0a52088ec6c5d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a0a52088ec6c5d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a0a52088ec6c5d1)]
    fn reference_3a0a52088ec6c5d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a0a52088ec6c5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3d881c7c9b7c3ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3D881C7C9B7C3EC,
        GROUP_NAME,
        "count_python_b_d_d_s_d3d881c7c9b7c3ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3d881c7c9b7c3ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3d881c7c9b7c3ec)]
    fn native_d3d881c7c9b7c3ec(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3d881c7c9b7c3ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3d881c7c9b7c3ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3D881C7C9B7C3EC,
        GROUP_NAME,
        "count_rust_b_d_d_s_d3d881c7c9b7c3ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3d881c7c9b7c3ec)]
    fn rust_d3d881c7c9b7c3ec(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3d881c7c9b7c3ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3d881c7c9b7c3ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3D881C7C9B7C3EC,
        GROUP_NAME,
        "count_rust_b_d_d_s_d3d881c7c9b7c3ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3d881c7c9b7c3ec)]
    fn reference_d3d881c7c9b7c3ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3d881c7c9b7c3ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3570179ac4a3c75e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3570179AC4A3C75E,
        GROUP_NAME,
        "count_python_b_d_4_3_3570179ac4a3c75e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3570179ac4a3c75e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3570179ac4a3c75e)]
    fn native_3570179ac4a3c75e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3570179ac4a3c75e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3570179ac4a3c75e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3570179AC4A3C75E,
        GROUP_NAME,
        "count_rust_b_d_4_3_3570179ac4a3c75e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3570179ac4a3c75e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3570179ac4a3c75e)]
    fn rust_3570179ac4a3c75e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3570179ac4a3c75e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3570179ac4a3c75e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3570179AC4A3C75E,
        GROUP_NAME,
        "count_rust_b_d_4_3_3570179ac4a3c75e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3570179ac4a3c75e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3570179ac4a3c75e)]
    fn reference_3570179ac4a3c75e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3570179ac4a3c75e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f352e5dce0ce417c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F352E5DCE0CE417C,
        GROUP_NAME,
        "count_python_b_d_1_3_f352e5dce0ce417c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f352e5dce0ce417c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f352e5dce0ce417c)]
    fn native_f352e5dce0ce417c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f352e5dce0ce417c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f352e5dce0ce417c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F352E5DCE0CE417C,
        GROUP_NAME,
        "count_rust_b_d_1_3_f352e5dce0ce417c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f352e5dce0ce417c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f352e5dce0ce417c)]
    fn rust_f352e5dce0ce417c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f352e5dce0ce417c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f352e5dce0ce417c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F352E5DCE0CE417C,
        GROUP_NAME,
        "count_rust_b_d_1_3_f352e5dce0ce417c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f352e5dce0ce417c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f352e5dce0ce417c)]
    fn reference_f352e5dce0ce417c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f352e5dce0ce417c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_601547b8aeb3174d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_601547B8AEB3174D,
        GROUP_NAME,
        "count_python_b_w_write_register_601547b8aeb3174d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::space_run(args = (8usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::alternating(args = (10usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_601547b8aeb3174d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_601547b8aeb3174d)]
    fn native_601547b8aeb3174d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_601547b8aeb3174d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_601547b8aeb3174d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_601547B8AEB3174D,
        GROUP_NAME,
        "count_rust_b_w_write_register_601547b8aeb3174d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_601547b8aeb3174d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_601547b8aeb3174d)]
    fn rust_601547b8aeb3174d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_601547b8aeb3174d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_601547b8aeb3174d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_601547B8AEB3174D,
        GROUP_NAME,
        "count_rust_b_w_write_register_601547b8aeb3174d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_601547b8aeb3174d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_601547b8aeb3174d)]
    fn reference_601547b8aeb3174d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_601547b8aeb3174d"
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
                criterion::BenchmarkId::new(NATIVE_C786B28235D48008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c786b28235d48008(regime);
                    bencher.iter(|| native_c786b28235d48008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C786B28235D48008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c786b28235d48008(regime);
                    bencher.iter(|| rust_c786b28235d48008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C786B28235D48008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c786b28235d48008(regime);
                    bencher.iter(|| reference_c786b28235d48008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8DBEF4D94B1798C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8dbef4d94b1798c(regime);
                    bencher.iter(|| native_f8dbef4d94b1798c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8DBEF4D94B1798C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8dbef4d94b1798c(regime);
                    bencher.iter(|| rust_f8dbef4d94b1798c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8DBEF4D94B1798C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8dbef4d94b1798c(regime);
                    bencher.iter(|| reference_f8dbef4d94b1798c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_540A9E27FC8EC7C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_540a9e27fc8ec7c6(regime);
                    bencher.iter(|| native_540a9e27fc8ec7c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_540A9E27FC8EC7C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_540a9e27fc8ec7c6(regime);
                    bencher.iter(|| rust_540a9e27fc8ec7c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_540A9E27FC8EC7C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_540a9e27fc8ec7c6(regime);
                    bencher.iter(|| reference_540a9e27fc8ec7c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28F72D4D8367F118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28f72d4d8367f118(regime);
                    bencher.iter(|| native_28f72d4d8367f118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28F72D4D8367F118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28f72d4d8367f118(regime);
                    bencher.iter(|| rust_28f72d4d8367f118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28F72D4D8367F118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28f72d4d8367f118(regime);
                    bencher.iter(|| reference_28f72d4d8367f118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1B5189F74E0D918.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1b5189f74e0d918(regime);
                    bencher.iter(|| native_c1b5189f74e0d918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1B5189F74E0D918.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1b5189f74e0d918(regime);
                    bencher.iter(|| rust_c1b5189f74e0d918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1B5189F74E0D918.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1b5189f74e0d918(regime);
                    bencher.iter(|| reference_c1b5189f74e0d918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22C6A74140EC1E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22c6a74140ec1e66(regime);
                    bencher.iter(|| native_22c6a74140ec1e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22C6A74140EC1E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22c6a74140ec1e66(regime);
                    bencher.iter(|| rust_22c6a74140ec1e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22C6A74140EC1E66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22c6a74140ec1e66(regime);
                    bencher.iter(|| reference_22c6a74140ec1e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74D0404D8674E217.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74d0404d8674e217(regime);
                    bencher.iter(|| native_74d0404d8674e217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74D0404D8674E217.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74d0404d8674e217(regime);
                    bencher.iter(|| rust_74d0404d8674e217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74D0404D8674E217.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74d0404d8674e217(regime);
                    bencher.iter(|| reference_74d0404d8674e217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CFB0FC4BD0270F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cfb0fc4bd0270f2(regime);
                    bencher.iter(|| native_9cfb0fc4bd0270f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CFB0FC4BD0270F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cfb0fc4bd0270f2(regime);
                    bencher.iter(|| rust_9cfb0fc4bd0270f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CFB0FC4BD0270F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cfb0fc4bd0270f2(regime);
                    bencher.iter(|| reference_9cfb0fc4bd0270f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF55C54F0187A59A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf55c54f0187a59a(regime);
                    bencher.iter(|| native_cf55c54f0187a59a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF55C54F0187A59A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf55c54f0187a59a(regime);
                    bencher.iter(|| rust_cf55c54f0187a59a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF55C54F0187A59A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf55c54f0187a59a(regime);
                    bencher.iter(|| reference_cf55c54f0187a59a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E9188C2D2A88AAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e9188c2d2a88aaa(regime);
                    bencher.iter(|| native_6e9188c2d2a88aaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E9188C2D2A88AAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e9188c2d2a88aaa(regime);
                    bencher.iter(|| rust_6e9188c2d2a88aaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E9188C2D2A88AAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e9188c2d2a88aaa(regime);
                    bencher.iter(|| reference_6e9188c2d2a88aaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A163DA97C0A0AAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a163da97c0a0aaa5(regime);
                    bencher.iter(|| native_a163da97c0a0aaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A163DA97C0A0AAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a163da97c0a0aaa5(regime);
                    bencher.iter(|| rust_a163da97c0a0aaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A163DA97C0A0AAA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a163da97c0a0aaa5(regime);
                    bencher.iter(|| reference_a163da97c0a0aaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84ABCC1C01B4164F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84abcc1c01b4164f(regime);
                    bencher.iter(|| native_84abcc1c01b4164f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84ABCC1C01B4164F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84abcc1c01b4164f(regime);
                    bencher.iter(|| rust_84abcc1c01b4164f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84ABCC1C01B4164F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84abcc1c01b4164f(regime);
                    bencher.iter(|| reference_84abcc1c01b4164f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBE7EC777C6A21AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbe7ec777c6a21aa(regime);
                    bencher.iter(|| native_bbe7ec777c6a21aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBE7EC777C6A21AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbe7ec777c6a21aa(regime);
                    bencher.iter(|| rust_bbe7ec777c6a21aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBE7EC777C6A21AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbe7ec777c6a21aa(regime);
                    bencher.iter(|| reference_bbe7ec777c6a21aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_521C1BC0B5ECD90A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_521c1bc0b5ecd90a(regime);
                    bencher.iter(|| native_521c1bc0b5ecd90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_521C1BC0B5ECD90A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_521c1bc0b5ecd90a(regime);
                    bencher.iter(|| rust_521c1bc0b5ecd90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_521C1BC0B5ECD90A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_521c1bc0b5ecd90a(regime);
                    bencher.iter(|| reference_521c1bc0b5ecd90a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FECDD10A14CBDA86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fecdd10a14cbda86(regime);
                    bencher.iter(|| native_fecdd10a14cbda86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FECDD10A14CBDA86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fecdd10a14cbda86(regime);
                    bencher.iter(|| rust_fecdd10a14cbda86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FECDD10A14CBDA86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fecdd10a14cbda86(regime);
                    bencher.iter(|| reference_fecdd10a14cbda86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E585506CA52BCA14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e585506ca52bca14(regime);
                    bencher.iter(|| native_e585506ca52bca14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E585506CA52BCA14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e585506ca52bca14(regime);
                    bencher.iter(|| rust_e585506ca52bca14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E585506CA52BCA14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e585506ca52bca14(regime);
                    bencher.iter(|| reference_e585506ca52bca14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83EC37BC574B88EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83ec37bc574b88ec(regime);
                    bencher.iter(|| native_83ec37bc574b88ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83EC37BC574B88EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83ec37bc574b88ec(regime);
                    bencher.iter(|| rust_83ec37bc574b88ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83EC37BC574B88EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83ec37bc574b88ec(regime);
                    bencher.iter(|| reference_83ec37bc574b88ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F89969A97E7BDB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f89969a97e7bdb7(regime);
                    bencher.iter(|| native_4f89969a97e7bdb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F89969A97E7BDB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f89969a97e7bdb7(regime);
                    bencher.iter(|| rust_4f89969a97e7bdb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F89969A97E7BDB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f89969a97e7bdb7(regime);
                    bencher.iter(|| reference_4f89969a97e7bdb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F56E45B86694BF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f56e45b86694bf0(regime);
                    bencher.iter(|| native_9f56e45b86694bf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F56E45B86694BF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f56e45b86694bf0(regime);
                    bencher.iter(|| rust_9f56e45b86694bf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F56E45B86694BF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f56e45b86694bf0(regime);
                    bencher.iter(|| reference_9f56e45b86694bf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D01BA750FF180511.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d01ba750ff180511(regime);
                    bencher.iter(|| native_d01ba750ff180511(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D01BA750FF180511.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d01ba750ff180511(regime);
                    bencher.iter(|| rust_d01ba750ff180511(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D01BA750FF180511.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d01ba750ff180511(regime);
                    bencher.iter(|| reference_d01ba750ff180511(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF6BAB039BFDFA42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af6bab039bfdfa42(regime);
                    bencher.iter(|| native_af6bab039bfdfa42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF6BAB039BFDFA42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af6bab039bfdfa42(regime);
                    bencher.iter(|| rust_af6bab039bfdfa42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF6BAB039BFDFA42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af6bab039bfdfa42(regime);
                    bencher.iter(|| reference_af6bab039bfdfa42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8D451158B611680.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8d451158b611680(regime);
                    bencher.iter(|| native_c8d451158b611680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8D451158B611680.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8d451158b611680(regime);
                    bencher.iter(|| rust_c8d451158b611680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8D451158B611680.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8d451158b611680(regime);
                    bencher.iter(|| reference_c8d451158b611680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7B4B42EF2562C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7b4b42ef2562c57(regime);
                    bencher.iter(|| native_f7b4b42ef2562c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7B4B42EF2562C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7b4b42ef2562c57(regime);
                    bencher.iter(|| rust_f7b4b42ef2562c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7B4B42EF2562C57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7b4b42ef2562c57(regime);
                    bencher.iter(|| reference_f7b4b42ef2562c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7118939561D8897A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7118939561d8897a(regime);
                    bencher.iter(|| native_7118939561d8897a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7118939561D8897A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7118939561d8897a(regime);
                    bencher.iter(|| rust_7118939561d8897a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7118939561D8897A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7118939561d8897a(regime);
                    bencher.iter(|| reference_7118939561d8897a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B1E752EB3500196.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b1e752eb3500196(regime);
                    bencher.iter(|| native_1b1e752eb3500196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B1E752EB3500196.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b1e752eb3500196(regime);
                    bencher.iter(|| rust_1b1e752eb3500196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B1E752EB3500196.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b1e752eb3500196(regime);
                    bencher.iter(|| reference_1b1e752eb3500196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB0C469E6E73DEEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db0c469e6e73deec(regime);
                    bencher.iter(|| native_db0c469e6e73deec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB0C469E6E73DEEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db0c469e6e73deec(regime);
                    bencher.iter(|| rust_db0c469e6e73deec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB0C469E6E73DEEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db0c469e6e73deec(regime);
                    bencher.iter(|| reference_db0c469e6e73deec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0DE1391D6BF6A0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0de1391d6bf6a0e(regime);
                    bencher.iter(|| native_e0de1391d6bf6a0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0DE1391D6BF6A0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0de1391d6bf6a0e(regime);
                    bencher.iter(|| rust_e0de1391d6bf6a0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0DE1391D6BF6A0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0de1391d6bf6a0e(regime);
                    bencher.iter(|| reference_e0de1391d6bf6a0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A0A52088EC6C5D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a0a52088ec6c5d1(regime);
                    bencher.iter(|| native_3a0a52088ec6c5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A0A52088EC6C5D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a0a52088ec6c5d1(regime);
                    bencher.iter(|| rust_3a0a52088ec6c5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A0A52088EC6C5D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a0a52088ec6c5d1(regime);
                    bencher.iter(|| reference_3a0a52088ec6c5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3D881C7C9B7C3EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3d881c7c9b7c3ec(regime);
                    bencher.iter(|| native_d3d881c7c9b7c3ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3D881C7C9B7C3EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3d881c7c9b7c3ec(regime);
                    bencher.iter(|| rust_d3d881c7c9b7c3ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3D881C7C9B7C3EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3d881c7c9b7c3ec(regime);
                    bencher.iter(|| reference_d3d881c7c9b7c3ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3570179AC4A3C75E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3570179ac4a3c75e(regime);
                    bencher.iter(|| native_3570179ac4a3c75e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3570179AC4A3C75E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3570179ac4a3c75e(regime);
                    bencher.iter(|| rust_3570179ac4a3c75e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3570179AC4A3C75E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3570179ac4a3c75e(regime);
                    bencher.iter(|| reference_3570179ac4a3c75e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F352E5DCE0CE417C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f352e5dce0ce417c(regime);
                    bencher.iter(|| native_f352e5dce0ce417c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F352E5DCE0CE417C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f352e5dce0ce417c(regime);
                    bencher.iter(|| rust_f352e5dce0ce417c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F352E5DCE0CE417C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f352e5dce0ce417c(regime);
                    bencher.iter(|| reference_f352e5dce0ce417c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_601547B8AEB3174D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_601547b8aeb3174d(regime);
                    bencher.iter(|| native_601547b8aeb3174d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_601547B8AEB3174D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_601547b8aeb3174d(regime);
                    bencher.iter(|| rust_601547b8aeb3174d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_601547B8AEB3174D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_601547b8aeb3174d(regime);
                    bencher.iter(|| reference_601547b8aeb3174d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C786B28235D48008 , RUST_C786B28235D48008 , REFERENCE_C786B28235D48008 , NATIVE_F8DBEF4D94B1798C , RUST_F8DBEF4D94B1798C , REFERENCE_F8DBEF4D94B1798C , NATIVE_540A9E27FC8EC7C6 , RUST_540A9E27FC8EC7C6 , REFERENCE_540A9E27FC8EC7C6 , NATIVE_28F72D4D8367F118 , RUST_28F72D4D8367F118 , REFERENCE_28F72D4D8367F118 , NATIVE_C1B5189F74E0D918 , RUST_C1B5189F74E0D918 , REFERENCE_C1B5189F74E0D918 , NATIVE_22C6A74140EC1E66 , RUST_22C6A74140EC1E66 , REFERENCE_22C6A74140EC1E66 , NATIVE_74D0404D8674E217 , RUST_74D0404D8674E217 , REFERENCE_74D0404D8674E217 , NATIVE_9CFB0FC4BD0270F2 , RUST_9CFB0FC4BD0270F2 , REFERENCE_9CFB0FC4BD0270F2 , NATIVE_CF55C54F0187A59A , RUST_CF55C54F0187A59A , REFERENCE_CF55C54F0187A59A , NATIVE_6E9188C2D2A88AAA , RUST_6E9188C2D2A88AAA , REFERENCE_6E9188C2D2A88AAA , NATIVE_A163DA97C0A0AAA5 , RUST_A163DA97C0A0AAA5 , REFERENCE_A163DA97C0A0AAA5 , NATIVE_84ABCC1C01B4164F , RUST_84ABCC1C01B4164F , REFERENCE_84ABCC1C01B4164F , NATIVE_BBE7EC777C6A21AA , RUST_BBE7EC777C6A21AA , REFERENCE_BBE7EC777C6A21AA , NATIVE_521C1BC0B5ECD90A , RUST_521C1BC0B5ECD90A , REFERENCE_521C1BC0B5ECD90A , NATIVE_FECDD10A14CBDA86 , RUST_FECDD10A14CBDA86 , REFERENCE_FECDD10A14CBDA86 , NATIVE_E585506CA52BCA14 , RUST_E585506CA52BCA14 , REFERENCE_E585506CA52BCA14 , NATIVE_83EC37BC574B88EC , RUST_83EC37BC574B88EC , REFERENCE_83EC37BC574B88EC , NATIVE_4F89969A97E7BDB7 , RUST_4F89969A97E7BDB7 , REFERENCE_4F89969A97E7BDB7 , NATIVE_9F56E45B86694BF0 , RUST_9F56E45B86694BF0 , REFERENCE_9F56E45B86694BF0 , NATIVE_D01BA750FF180511 , RUST_D01BA750FF180511 , REFERENCE_D01BA750FF180511 , NATIVE_AF6BAB039BFDFA42 , RUST_AF6BAB039BFDFA42 , REFERENCE_AF6BAB039BFDFA42 , NATIVE_C8D451158B611680 , RUST_C8D451158B611680 , REFERENCE_C8D451158B611680 , NATIVE_F7B4B42EF2562C57 , RUST_F7B4B42EF2562C57 , REFERENCE_F7B4B42EF2562C57 , NATIVE_7118939561D8897A , RUST_7118939561D8897A , REFERENCE_7118939561D8897A , NATIVE_1B1E752EB3500196 , RUST_1B1E752EB3500196 , REFERENCE_1B1E752EB3500196 , NATIVE_DB0C469E6E73DEEC , RUST_DB0C469E6E73DEEC , REFERENCE_DB0C469E6E73DEEC , NATIVE_E0DE1391D6BF6A0E , RUST_E0DE1391D6BF6A0E , REFERENCE_E0DE1391D6BF6A0E , NATIVE_3A0A52088EC6C5D1 , RUST_3A0A52088EC6C5D1 , REFERENCE_3A0A52088EC6C5D1 , NATIVE_D3D881C7C9B7C3EC , RUST_D3D881C7C9B7C3EC , REFERENCE_D3D881C7C9B7C3EC , NATIVE_3570179AC4A3C75E , RUST_3570179AC4A3C75E , REFERENCE_3570179AC4A3C75E , NATIVE_F352E5DCE0CE417C , RUST_F352E5DCE0CE417C , REFERENCE_F352E5DCE0CE417C , NATIVE_601547B8AEB3174D , RUST_601547B8AEB3174D , REFERENCE_601547B8AEB3174D] , } , } ,);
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
