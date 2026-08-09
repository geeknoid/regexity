//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_005";
regexity::regex!(
    Native0,
    "^v?(\\d+\\.){1}((\\d|[a-z])+\\.)*(\\d|[a-z])+$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^v?(\\d+\\.){1}((\\d|[a-z])+\\.)*(\\d|[a-z])+$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^m?(\\d{6}_?\\d{6})(\\D.*)?$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^m?(\\d{6}_?\\d{6})(\\D.*)?$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:\\[?)(\\d{1,2})\\.(\\d{1,2})\\.(\\d{1,2})(?:\\]\\([^)]*\\))? [\\(/]\\s?\\d{4}-\\d{2}-\\d{2}\\)?",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?:\\[?)(\\d{1,2})\\.(\\d{1,2})\\.(\\d{1,2})(?:\\]\\([^)]*\\))? [\\(/]\\s?\\d{4}-\\d{2}-\\d{2}\\)?",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^-?((\\d+(\\.\\d+)?)|(\\.\\d+))([eE][-+]?\\d+)?$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^-?((\\d+(\\.\\d+)?)|(\\.\\d+))([eE][-+]?\\d+)?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^\\[?(?P<ip>(?:(?:(?:[0-9a-f]{1,4}:){1,6}(?:[0-9a-f]{1,4})?(?:(?::[0-9a-f]{1,4}){1,6}))|(?:\\d{1,3}\\.){3}\\d{1,3}))\\]?(?::(?P<port>\\d+))?$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^\\[?(?P<ip>(?:(?:(?:[0-9a-f]{1,4}:){1,6}(?:[0-9a-f]{1,4})?(?:(?::[0-9a-f]{1,4}){1,6}))|(?:\\d{1,3}\\.){3}\\d{1,3}))\\]?(?::(?P<port>\\d+))?$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^-?(0|[1-9]\\d*)(\\.\\d+)?([eE][+-]?\\d+)?$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^-?(0|[1-9]\\d*)(\\.\\d+)?([eE][+-]?\\d+)?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\\\?([\\w_]+\\\\)+m(\\d{6}_?\\d{6})(\\D.*)?$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^\\\\?([\\w_]+\\\\)+m(\\d{6}_?\\d{6})(\\D.*)?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\A-?\\d+(\\.\\d*)?\\z", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\A-?\\d+(\\.\\d*)?\\z", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\A(?:::)?(?:[a-z]\\w*::)*[a-z_]\\w*\\z",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\A(?:::)?(?:[a-z]\\w*::)*[a-z_]\\w*\\z",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?:\\w+\\:{2}|@)?[a-z0-9\\_\\-\\.\\/]+$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?:\\w+\\:{2}|@)?[a-z0-9\\_\\-\\.\\/]+$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:final\\s+|abstract\\s+)?class\\s+\\w+",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?:final\\s+|abstract\\s+)?class\\s+\\w+",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\A(?:\\\\A|\\^)?#(?:\\\\s[*+?]?|\\s)*",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\A(?:\\\\A|\\^)?#(?:\\\\s[*+?]?|\\s)*",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*+(?:\\\\[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*+)++$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*+(?:\\\\[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*+)++$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\A\\d(_?\\d)*\\z", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\A\\d(_?\\d)*\\z", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[a-zA-Z_\\x80-\\xff](?:[\\\\]?[a-zA-Z0-9_\\x80-\\xff]+)*$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[a-zA-Z_\\x80-\\xff](?:[\\\\]?[a-zA-Z0-9_\\x80-\\xff]+)*$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[^\\W\\d]\\w*(?:::\\w+)*\\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[^\\W\\d]\\w*(?:::\\w+)*\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\Ahttps://([\\w-]+\\.lovable\\.app(?:/[\\w.-]*)*)/?\\z",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\Ahttps://([\\w-]+\\.lovable\\.app(?:/[\\w.-]*)*)/?\\z",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^<(\\s*.+?\\/\\s*|\\s*(img|br|input|hr|area|base|basefont|col|frame|isindex|link|meta|param)(\\s.+?)?)>$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^<(\\s*.+?\\/\\s*|\\s*(img|br|input|hr|area|base|basefont|col|frame|isindex|link|meta|param)(\\s.+?)?)>$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^d:(-?[0-9]+\\.?[0-9]*(E[+-][0-9]+)?);(.*)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^d:(-?[0-9]+\\.?[0-9]*(E[+-][0-9]+)?);(.*)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^HTTP/(\\d\\.\\d)\\s+(\\d+)(\\s*.*)?",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^HTTP/(\\d\\.\\d)\\s+(\\d+)(\\s*.*)?",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^/(.+?)(/.*)?$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^/(.+?)(/.*)?$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\[(.+?)\\](?:\\[.+?\\])?$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\[(.+?)\\](?:\\[.+?\\])?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^unix://([^\\?]+)(?<options>\\?.+)?$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^unix://([^\\?]+)(?<options>\\?.+)?$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^--([\\w-]+)(?:=(.*))?$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^--([\\w-]+)(?:=(.*))?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^-([\\w-]+)(?:=(.*))?$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^-([\\w-]+)(?:=(.*))?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^/([^=]+)=?(.+)?", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^/([^=]+)=?(.+)?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^distccd\\[(\\d+)\\] (\\([^\\)]+\\))? ?(.*)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^distccd\\[(\\d+)\\] (\\([^\\)]+\\))? ?(.*)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^/([a-z]{2})(?:/.*)?$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^/([a-z]{2})(?:/.*)?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^I have the following (draft|page|post)s?(?: (in|under) \"([^\"]+)\")?:$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^I have the following (draft|page|post)s?(?: (in|under) \"([^\"]+)\")?:$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^- (Chg|Enh|Bug|New)( #\\d+(, #\\d+)*)?: .+",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^- (Chg|Enh|Bug|New)( #\\d+(, #\\d+)*)?: .+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\A\\[plaintext\\]$\\n(.*)\\n^\\[/plaintext\\]$(?:\\s^\\[attachments\\]$\\n(.*)\\n^\\[/attachments\\]$)?(?:\\s^\\[elided\\]$\\n(.*)\\n^\\[/elided\\]$)?",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\A\\[plaintext\\]$\\n(.*)\\n^\\[/plaintext\\]$(?:\\s^\\[attachments\\]$\\n(.*)\\n^\\[/attachments\\]$)?(?:\\s^\\[elided\\]$\\n(.*)\\n^\\[/elided\\]$)?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^%YAML[: ][\\d.]++[^\\n]*+\\n", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^%YAML[: ][\\d.]++[^\\n]*+\\n", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12921usize,
        id: "aecbd9ab4cd3feb2",
        pattern: "^v?(\\d+\\.){1}((\\d|[a-z])+\\.)*(\\d|[a-z])+$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
        dialect: "pcre",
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
        index: 12707usize,
        id: "554297f150aab854",
        pattern: "^m?(\\d{6}_?\\d{6})(\\D.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/BaseMigrateController.php",
        dialect: "pcre",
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
        index: 9213usize,
        id: "6dc13b3df36f6c8a",
        pattern: "^(?:\\[?)(\\d{1,2})\\.(\\d{1,2})\\.(\\d{1,2})(?:\\]\\([^)]*\\))? [\\(/]\\s?\\d{4}-\\d{2}-\\d{2}\\)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/Rakefile",
        dialect: "pcre",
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
        index: 10334usize,
        id: "4f0ef184140b9311",
        pattern: "^-?((\\d+(\\.\\d+)?)|(\\.\\d+))([eE][-+]?\\d+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/command_line/trollop.rb",
        dialect: "pcre",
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
        index: 11910usize,
        id: "b6bcdf7b4731be1e",
        pattern: "^\\[?(?P<ip>(?:(?:(?:[0-9a-f]{1,4}:){1,6}(?:[0-9a-f]{1,4})?(?:(?::[0-9a-f]{1,4}){1,6}))|(?:\\d{1,3}\\.){3}\\d{1,3}))\\]?(?::(?P<port>\\d+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/Request.php",
        dialect: "pcre",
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
        index: 10337usize,
        id: "cc9e337901bcfd42",
        pattern: "^-?(0|[1-9]\\d*)(\\.\\d+)?([eE][+-]?\\d+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
        dialect: "pcre",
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
        index: 11933usize,
        id: "e7471fb8ae361457",
        pattern: "^\\\\?([\\w_]+\\\\)+m(\\d{6}_?\\d{6})(\\D.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/BaseMigrateController.php",
        dialect: "pcre",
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
        index: 7060usize,
        id: "797b0894a0230dcd",
        pattern: "\\A-?\\d+(\\.\\d*)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
        dialect: "pcre",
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
        index: 6991usize,
        id: "93ad3dabd44ac5fa",
        pattern: "\\A(?:::)?(?:[a-z]\\w*::)*[a-z_]\\w*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
        dialect: "pcre",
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
        index: 9229usize,
        id: "a46a273c5c6c4890",
        pattern: "^(?:\\w+\\:{2}|@)?[a-z0-9\\_\\-\\.\\/]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/Partial.php",
        dialect: "pcre",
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
        index: 9266usize,
        id: "2e852f7519d7866c",
        pattern: "^(?:final\\s+|abstract\\s+)?class\\s+\\w+",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/SingleCoversClassInTests.php",
        dialect: "pcre",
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
        index: 6997usize,
        id: "aafb21c8a542a0e6",
        pattern: "\\A(?:\\\\A|\\^)?#(?:\\\\s[*+?]?|\\s)*",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/copyright.rb",
        dialect: "pcre",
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
        index: 11601usize,
        id: "651dd1fdae909ac7",
        pattern: "^[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*+(?:\\\\[a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*+)++$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/DependencyInjection/Compiler/ResolveClassPass.php",
        dialect: "pcre",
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
        index: 7182usize,
        id: "1e6da7b5fd9986d5",
        pattern: "\\A\\d(_?\\d)*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/migration.rb",
        dialect: "pcre",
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
        index: 11603usize,
        id: "18c0d36f7325c3cb",
        pattern: "^[a-zA-Z_\\x80-\\xff](?:[\\\\]?[a-zA-Z0-9_\\x80-\\xff]+)*$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Config/FileFilter.php",
        dialect: "pcre",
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
        index: 11383usize,
        id: "0f5d20faa3f57149",
        pattern: "^[^\\W\\d]\\w*(?:::\\w+)*\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
        dialect: "pcre",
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
        index: 7219usize,
        id: "4406d5d445a255fa",
        pattern: "\\Ahttps://([\\w-]+\\.lovable\\.app(?:/[\\w.-]*)*)/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/lovable_tag.rb",
        dialect: "pcre",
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
        index: 10574usize,
        id: "55a5dc6521ecbc38",
        pattern: "^<(\\s*.+?\\/\\s*|\\s*(img|br|input|hr|area|base|basefont|col|frame|isindex|link|meta|param)(\\s.+?)?)>$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Helpers/Truncator.php",
        dialect: "pcre",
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
        index: 12436usize,
        id: "49814efbe1950b60",
        pattern: "^d:(-?[0-9]+\\.?[0-9]*(E[+-][0-9]+)?);(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/upgradephp/upgrade.php",
        dialect: "pcre",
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
        index: 10731usize,
        id: "a8deb1bb0d5648c8",
        pattern: "^HTTP/(\\d\\.\\d)\\s+(\\d+)(\\s*.*)?",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Http.php",
        dialect: "pcre",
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
        index: 10422usize,
        id: "f885802bd75fad64",
        pattern: "^/(.+?)(/.*)?$",
        engine: "NGINX PCRE",
        url: "https://github.com/PencilCode/pencilcode/blob/40947d9a578fe5b926979198f1957f6ec6df486d/nginx/nginx_site.conf",
        dialect: "pcre",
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
        index: 11882usize,
        id: "f02abe499843a649",
        pattern: "^\\[(.+?)\\](?:\\[.+?\\])?$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
        dialect: "pcre",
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
        index: 12891usize,
        id: "7ce69fcb753e8f41",
        pattern: "^unix://([^\\?]+)(?<options>\\?.+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Session/drivers/Session_redis_driver.php",
        dialect: "pcre",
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
        index: 10304usize,
        id: "70c29ca30bb065f6",
        pattern: "^--([\\w-]+)(?:=(.*))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/Request.php",
        dialect: "pcre",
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
        index: 10297usize,
        id: "c6d4ae2e1c322ceb",
        pattern: "^-([\\w-]+)(?:=(.*))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/Request.php",
        dialect: "pcre",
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
        index: 10429usize,
        id: "87af60b17b02b310",
        pattern: "^/([^=]+)=?(.+)?",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/gbdriver.pm",
        dialect: "pcre",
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
        index: 12477usize,
        id: "68a872fc0d9f8c7c",
        pattern: "^distccd\\[(\\d+)\\] (\\([^\\)]+\\))? ?(.*)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_distcc.c",
        dialect: "pcre",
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
        index: 10431usize,
        id: "b06c0f3c764962ff",
        pattern: "^/([a-z]{2})(?:/.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Dispatcher.php",
        dialect: "pcre",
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
        index: 10757usize,
        id: "eb28ad800fece82a",
        pattern: "^I have the following (draft|page|post)s?(?: (in|under) \"([^\"]+)\")?:$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
        dialect: "pcre",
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
        index: 10291usize,
        id: "7f9c046f0bf0dce2",
        pattern: "^- (Chg|Enh|Bug|New)( #\\d+(, #\\d+)*)?: .+",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/ReleaseController.php",
        dialect: "pcre",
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
        index: 7179usize,
        id: "fa95d193f1631766",
        pattern: "\\A\\[plaintext\\]$\\n(.*)\\n^\\[/plaintext\\]$(?:\\s^\\[attachments\\]$\\n(.*)\\n^\\[/attachments\\]$)?(?:\\s^\\[elided\\]$\\n(.*)\\n^\\[/elided\\]$)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/email_cook.rb",
        dialect: "pcre",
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
        index: 8711usize,
        id: "0c40878453490e80",
        pattern: "^%YAML[: ][\\d.]++[^\\n]*+\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Yaml/Parser.php",
        dialect: "pcre",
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
    fn setup_native_aecbd9ab4cd3feb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AECBD9AB4CD3FEB2,
        GROUP_NAME,
        "count_pcre_v_d_1_d_aecbd9ab4cd3feb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aecbd9ab4cd3feb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aecbd9ab4cd3feb2)]
    fn native_aecbd9ab4cd3feb2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aecbd9ab4cd3feb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aecbd9ab4cd3feb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AECBD9AB4CD3FEB2,
        GROUP_NAME,
        "count_rust_v_d_1_d_aecbd9ab4cd3feb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aecbd9ab4cd3feb2)]
    fn rust_aecbd9ab4cd3feb2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aecbd9ab4cd3feb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aecbd9ab4cd3feb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AECBD9AB4CD3FEB2,
        GROUP_NAME,
        "count_rust_v_d_1_d_aecbd9ab4cd3feb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aecbd9ab4cd3feb2)]
    fn reference_aecbd9ab4cd3feb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aecbd9ab4cd3feb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_554297f150aab854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_554297F150AAB854,
        GROUP_NAME,
        "count_pcre_m_d_6_d_554297f150aab854"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_554297f150aab854)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_554297f150aab854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_554297f150aab854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_554297f150aab854)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_554297f150aab854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_554297f150aab854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_554297f150aab854)]
    #[bench::zero_run(args = (7usize), setup = setup_native_554297f150aab854)]
    #[bench::space_run(args = (8usize), setup = setup_native_554297f150aab854)]
    #[bench::newline_run(args = (9usize), setup = setup_native_554297f150aab854)]
    #[bench::alternating(args = (10usize), setup = setup_native_554297f150aab854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_554297f150aab854)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_554297f150aab854)]
    fn native_554297f150aab854(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_554297f150aab854"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_554297f150aab854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_554297F150AAB854,
        GROUP_NAME,
        "count_rust_m_d_6_d_554297f150aab854"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_554297f150aab854)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_554297f150aab854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_554297f150aab854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_554297f150aab854)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_554297f150aab854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_554297f150aab854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_554297f150aab854)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_554297f150aab854)]
    #[bench::space_run(args = (8usize), setup = setup_rust_554297f150aab854)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_554297f150aab854)]
    #[bench::alternating(args = (10usize), setup = setup_rust_554297f150aab854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_554297f150aab854)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_554297f150aab854)]
    fn rust_554297f150aab854(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_554297f150aab854"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_554297f150aab854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_554297F150AAB854,
        GROUP_NAME,
        "count_rust_m_d_6_d_554297f150aab854"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_554297f150aab854)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_554297f150aab854)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_554297f150aab854)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_554297f150aab854)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_554297f150aab854)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_554297f150aab854)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_554297f150aab854)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_554297f150aab854)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_554297f150aab854)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_554297f150aab854)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_554297f150aab854)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_554297f150aab854)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_554297f150aab854)]
    fn reference_554297f150aab854(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_554297f150aab854"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dc13b3df36f6c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DC13B3DF36F6C8A,
        GROUP_NAME,
        "count_pcre_d_1_2_d_6dc13b3df36f6c8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dc13b3df36f6c8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dc13b3df36f6c8a)]
    fn native_6dc13b3df36f6c8a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dc13b3df36f6c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6dc13b3df36f6c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DC13B3DF36F6C8A,
        GROUP_NAME,
        "count_rust_d_1_2_d_6dc13b3df36f6c8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6dc13b3df36f6c8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6dc13b3df36f6c8a)]
    fn rust_6dc13b3df36f6c8a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6dc13b3df36f6c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dc13b3df36f6c8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DC13B3DF36F6C8A,
        GROUP_NAME,
        "count_rust_d_1_2_d_6dc13b3df36f6c8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dc13b3df36f6c8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dc13b3df36f6c8a)]
    fn reference_6dc13b3df36f6c8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dc13b3df36f6c8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f0ef184140b9311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F0EF184140B9311,
        GROUP_NAME,
        "count_pcre_d_d_d_ee_4f0ef184140b9311"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f0ef184140b9311)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f0ef184140b9311)]
    fn native_4f0ef184140b9311(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f0ef184140b9311"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f0ef184140b9311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F0EF184140B9311,
        GROUP_NAME,
        "count_rust_d_d_d_ee_4f0ef184140b9311"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f0ef184140b9311)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f0ef184140b9311)]
    fn rust_4f0ef184140b9311(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f0ef184140b9311"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f0ef184140b9311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F0EF184140B9311,
        GROUP_NAME,
        "count_rust_d_d_d_ee_4f0ef184140b9311"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f0ef184140b9311)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f0ef184140b9311)]
    fn reference_4f0ef184140b9311(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f0ef184140b9311"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6bcdf7b4731be1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6BCDF7B4731BE1E,
        GROUP_NAME,
        "count_pcre_p_ip_0_9a_b6bcdf7b4731be1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6bcdf7b4731be1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6bcdf7b4731be1e)]
    fn native_b6bcdf7b4731be1e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6bcdf7b4731be1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6bcdf7b4731be1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6BCDF7B4731BE1E,
        GROUP_NAME,
        "count_rust_p_ip_0_9a_b6bcdf7b4731be1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6bcdf7b4731be1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6bcdf7b4731be1e)]
    fn rust_b6bcdf7b4731be1e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6bcdf7b4731be1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6bcdf7b4731be1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6BCDF7B4731BE1E,
        GROUP_NAME,
        "count_rust_p_ip_0_9a_b6bcdf7b4731be1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6bcdf7b4731be1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6bcdf7b4731be1e)]
    fn reference_b6bcdf7b4731be1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6bcdf7b4731be1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc9e337901bcfd42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC9E337901BCFD42,
        GROUP_NAME,
        "count_pcre_0_1_9_d_cc9e337901bcfd42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc9e337901bcfd42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc9e337901bcfd42)]
    fn native_cc9e337901bcfd42(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc9e337901bcfd42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc9e337901bcfd42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC9E337901BCFD42,
        GROUP_NAME,
        "count_rust_0_1_9_d_cc9e337901bcfd42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc9e337901bcfd42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc9e337901bcfd42)]
    fn rust_cc9e337901bcfd42(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc9e337901bcfd42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc9e337901bcfd42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC9E337901BCFD42,
        GROUP_NAME,
        "count_rust_0_1_9_d_cc9e337901bcfd42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc9e337901bcfd42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc9e337901bcfd42)]
    fn reference_cc9e337901bcfd42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc9e337901bcfd42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7471fb8ae361457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7471FB8AE361457,
        GROUP_NAME,
        "count_pcre_w_m_d_6_e7471fb8ae361457"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7471fb8ae361457)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7471fb8ae361457)]
    fn native_e7471fb8ae361457(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7471fb8ae361457"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7471fb8ae361457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7471FB8AE361457,
        GROUP_NAME,
        "count_rust_w_m_d_6_e7471fb8ae361457"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7471fb8ae361457)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7471fb8ae361457)]
    fn rust_e7471fb8ae361457(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7471fb8ae361457"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7471fb8ae361457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7471FB8AE361457,
        GROUP_NAME,
        "count_rust_w_m_d_6_e7471fb8ae361457"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7471fb8ae361457)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7471fb8ae361457)]
    fn reference_e7471fb8ae361457(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7471fb8ae361457"
        );
        std::hint::black_box(result)
    }
    fn setup_native_797b0894a0230dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_797B0894A0230DCD,
        GROUP_NAME,
        "count_pcre_a_d_d_z_797b0894a0230dcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::space_run(args = (8usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::alternating(args = (10usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_797b0894a0230dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_797b0894a0230dcd)]
    fn native_797b0894a0230dcd(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_797b0894a0230dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_797b0894a0230dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_797B0894A0230DCD,
        GROUP_NAME,
        "count_rust_a_d_d_z_797b0894a0230dcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_797b0894a0230dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_797b0894a0230dcd)]
    fn rust_797b0894a0230dcd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_797b0894a0230dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_797b0894a0230dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_797B0894A0230DCD,
        GROUP_NAME,
        "count_rust_a_d_d_z_797b0894a0230dcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_797b0894a0230dcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_797b0894a0230dcd)]
    fn reference_797b0894a0230dcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_797b0894a0230dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93ad3dabd44ac5fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93AD3DABD44AC5FA,
        GROUP_NAME,
        "count_rust_a_a_z_w_93ad3dabd44ac5fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93ad3dabd44ac5fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93ad3dabd44ac5fa)]
    fn rust_93ad3dabd44ac5fa(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93ad3dabd44ac5fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93ad3dabd44ac5fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93AD3DABD44AC5FA,
        GROUP_NAME,
        "count_rust_a_a_z_w_93ad3dabd44ac5fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93ad3dabd44ac5fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93ad3dabd44ac5fa)]
    fn reference_93ad3dabd44ac5fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93ad3dabd44ac5fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a46a273c5c6c4890(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A46A273C5C6C4890,
        GROUP_NAME,
        "count_pcre_w_2_a_z0_a46a273c5c6c4890"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::space_run(args = (8usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::alternating(args = (10usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a46a273c5c6c4890)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a46a273c5c6c4890)]
    fn native_a46a273c5c6c4890(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a46a273c5c6c4890"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a46a273c5c6c4890(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A46A273C5C6C4890,
        GROUP_NAME,
        "count_rust_w_2_a_z0_a46a273c5c6c4890"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a46a273c5c6c4890)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a46a273c5c6c4890)]
    fn rust_a46a273c5c6c4890(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a46a273c5c6c4890"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a46a273c5c6c4890(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A46A273C5C6C4890,
        GROUP_NAME,
        "count_rust_w_2_a_z0_a46a273c5c6c4890"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a46a273c5c6c4890)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a46a273c5c6c4890)]
    fn reference_a46a273c5c6c4890(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a46a273c5c6c4890"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e852f7519d7866c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E852F7519D7866C,
        GROUP_NAME,
        "count_rust_final_s_abstract_s_2e852f7519d7866c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e852f7519d7866c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e852f7519d7866c)]
    fn rust_2e852f7519d7866c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e852f7519d7866c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e852f7519d7866c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E852F7519D7866C,
        GROUP_NAME,
        "count_rust_final_s_abstract_s_2e852f7519d7866c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e852f7519d7866c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e852f7519d7866c)]
    fn reference_2e852f7519d7866c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e852f7519d7866c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aafb21c8a542a0e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAFB21C8A542A0E6,
        GROUP_NAME,
        "count_rust_a_a_s_s_aafb21c8a542a0e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aafb21c8a542a0e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aafb21c8a542a0e6)]
    fn rust_aafb21c8a542a0e6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aafb21c8a542a0e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aafb21c8a542a0e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAFB21C8A542A0E6,
        GROUP_NAME,
        "count_rust_a_a_s_s_aafb21c8a542a0e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aafb21c8a542a0e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aafb21c8a542a0e6)]
    fn reference_aafb21c8a542a0e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aafb21c8a542a0e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_651dd1fdae909ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_651DD1FDAE909AC7,
        GROUP_NAME,
        "count_pcre_a_za_z_x7f_651dd1fdae909ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::space_run(args = (8usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::alternating(args = (10usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_651dd1fdae909ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_651dd1fdae909ac7)]
    fn native_651dd1fdae909ac7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_651dd1fdae909ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_651dd1fdae909ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_651DD1FDAE909AC7,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_651dd1fdae909ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_651dd1fdae909ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_651dd1fdae909ac7)]
    fn rust_651dd1fdae909ac7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_651dd1fdae909ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_651dd1fdae909ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_651DD1FDAE909AC7,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_651dd1fdae909ac7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_651dd1fdae909ac7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_651dd1fdae909ac7)]
    fn reference_651dd1fdae909ac7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_651dd1fdae909ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e6da7b5fd9986d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E6DA7B5FD9986D5,
        GROUP_NAME,
        "count_rust_a_d_d_z_1e6da7b5fd9986d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e6da7b5fd9986d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e6da7b5fd9986d5)]
    fn rust_1e6da7b5fd9986d5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e6da7b5fd9986d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e6da7b5fd9986d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E6DA7B5FD9986D5,
        GROUP_NAME,
        "count_rust_a_d_d_z_1e6da7b5fd9986d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e6da7b5fd9986d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e6da7b5fd9986d5)]
    fn reference_1e6da7b5fd9986d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e6da7b5fd9986d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18c0d36f7325c3cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18C0D36F7325C3CB,
        GROUP_NAME,
        "count_pcre_a_za_z_x80_18c0d36f7325c3cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18c0d36f7325c3cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18c0d36f7325c3cb)]
    fn native_18c0d36f7325c3cb(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18c0d36f7325c3cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18c0d36f7325c3cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18C0D36F7325C3CB,
        GROUP_NAME,
        "count_rust_a_za_z_x80_18c0d36f7325c3cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18c0d36f7325c3cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18c0d36f7325c3cb)]
    fn rust_18c0d36f7325c3cb(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18c0d36f7325c3cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18c0d36f7325c3cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18C0D36F7325C3CB,
        GROUP_NAME,
        "count_rust_a_za_z_x80_18c0d36f7325c3cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18c0d36f7325c3cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18c0d36f7325c3cb)]
    fn reference_18c0d36f7325c3cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18c0d36f7325c3cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f5d20faa3f57149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F5D20FAA3F57149,
        GROUP_NAME,
        "count_rust_w_d_w_w_0f5d20faa3f57149"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f5d20faa3f57149)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f5d20faa3f57149)]
    fn rust_0f5d20faa3f57149(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f5d20faa3f57149"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f5d20faa3f57149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F5D20FAA3F57149,
        GROUP_NAME,
        "count_rust_w_d_w_w_0f5d20faa3f57149"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f5d20faa3f57149)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f5d20faa3f57149)]
    fn reference_0f5d20faa3f57149(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f5d20faa3f57149"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4406d5d445a255fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4406D5D445A255FA,
        GROUP_NAME,
        "count_rust_ahttps_w_lovable_app_4406d5d445a255fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4406d5d445a255fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4406d5d445a255fa)]
    fn rust_4406d5d445a255fa(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4406d5d445a255fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4406d5d445a255fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4406D5D445A255FA,
        GROUP_NAME,
        "count_rust_ahttps_w_lovable_app_4406d5d445a255fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4406d5d445a255fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4406d5d445a255fa)]
    fn reference_4406d5d445a255fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4406d5d445a255fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55a5dc6521ecbc38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55A5DC6521ECBC38,
        GROUP_NAME,
        "count_pcre_s_s_s_img_55a5dc6521ecbc38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::space_run(args = (8usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::alternating(args = (10usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55a5dc6521ecbc38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55a5dc6521ecbc38)]
    fn native_55a5dc6521ecbc38(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55a5dc6521ecbc38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55a5dc6521ecbc38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55A5DC6521ECBC38,
        GROUP_NAME,
        "count_rust_s_s_s_img_55a5dc6521ecbc38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55a5dc6521ecbc38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55a5dc6521ecbc38)]
    fn rust_55a5dc6521ecbc38(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55a5dc6521ecbc38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55a5dc6521ecbc38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55A5DC6521ECBC38,
        GROUP_NAME,
        "count_rust_s_s_s_img_55a5dc6521ecbc38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55a5dc6521ecbc38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55a5dc6521ecbc38)]
    fn reference_55a5dc6521ecbc38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55a5dc6521ecbc38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49814efbe1950b60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49814EFBE1950B60,
        GROUP_NAME,
        "count_rust_d_0_9_0_49814efbe1950b60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49814efbe1950b60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49814efbe1950b60)]
    fn rust_49814efbe1950b60(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49814efbe1950b60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49814efbe1950b60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49814EFBE1950B60,
        GROUP_NAME,
        "count_rust_d_0_9_0_49814efbe1950b60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49814efbe1950b60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49814efbe1950b60)]
    fn reference_49814efbe1950b60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49814efbe1950b60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8deb1bb0d5648c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8DEB1BB0D5648C8,
        GROUP_NAME,
        "count_pcre_http_d_d_s_a8deb1bb0d5648c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8deb1bb0d5648c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8deb1bb0d5648c8)]
    fn native_a8deb1bb0d5648c8(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8deb1bb0d5648c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8deb1bb0d5648c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8DEB1BB0D5648C8,
        GROUP_NAME,
        "count_rust_http_d_d_s_a8deb1bb0d5648c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8deb1bb0d5648c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8deb1bb0d5648c8)]
    fn rust_a8deb1bb0d5648c8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8deb1bb0d5648c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8deb1bb0d5648c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8DEB1BB0D5648C8,
        GROUP_NAME,
        "count_rust_http_d_d_s_a8deb1bb0d5648c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8deb1bb0d5648c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8deb1bb0d5648c8)]
    fn reference_a8deb1bb0d5648c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8deb1bb0d5648c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f885802bd75fad64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F885802BD75FAD64,
        GROUP_NAME,
        "count_pcre_pattern_f885802bd75fad64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f885802bd75fad64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f885802bd75fad64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f885802bd75fad64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f885802bd75fad64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f885802bd75fad64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f885802bd75fad64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f885802bd75fad64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f885802bd75fad64)]
    #[bench::space_run(args = (8usize), setup = setup_native_f885802bd75fad64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f885802bd75fad64)]
    #[bench::alternating(args = (10usize), setup = setup_native_f885802bd75fad64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f885802bd75fad64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f885802bd75fad64)]
    fn native_f885802bd75fad64(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f885802bd75fad64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f885802bd75fad64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F885802BD75FAD64,
        GROUP_NAME,
        "count_rust_pattern_f885802bd75fad64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f885802bd75fad64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f885802bd75fad64)]
    fn rust_f885802bd75fad64(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f885802bd75fad64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f885802bd75fad64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F885802BD75FAD64,
        GROUP_NAME,
        "count_rust_pattern_f885802bd75fad64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f885802bd75fad64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f885802bd75fad64)]
    fn reference_f885802bd75fad64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f885802bd75fad64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f02abe499843a649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F02ABE499843A649,
        GROUP_NAME,
        "count_pcre_pattern_f02abe499843a649"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f02abe499843a649)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f02abe499843a649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f02abe499843a649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f02abe499843a649)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f02abe499843a649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f02abe499843a649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f02abe499843a649)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f02abe499843a649)]
    #[bench::space_run(args = (8usize), setup = setup_native_f02abe499843a649)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f02abe499843a649)]
    #[bench::alternating(args = (10usize), setup = setup_native_f02abe499843a649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f02abe499843a649)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f02abe499843a649)]
    fn native_f02abe499843a649(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f02abe499843a649"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f02abe499843a649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F02ABE499843A649,
        GROUP_NAME,
        "count_rust_pattern_f02abe499843a649"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f02abe499843a649)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f02abe499843a649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f02abe499843a649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f02abe499843a649)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f02abe499843a649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f02abe499843a649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f02abe499843a649)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f02abe499843a649)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f02abe499843a649)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f02abe499843a649)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f02abe499843a649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f02abe499843a649)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f02abe499843a649)]
    fn rust_f02abe499843a649(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f02abe499843a649"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f02abe499843a649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F02ABE499843A649,
        GROUP_NAME,
        "count_rust_pattern_f02abe499843a649"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f02abe499843a649)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f02abe499843a649)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f02abe499843a649)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f02abe499843a649)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f02abe499843a649)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f02abe499843a649)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f02abe499843a649)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f02abe499843a649)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f02abe499843a649)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f02abe499843a649)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f02abe499843a649)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f02abe499843a649)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f02abe499843a649)]
    fn reference_f02abe499843a649(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f02abe499843a649"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ce69fcb753e8f41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CE69FCB753E8F41,
        GROUP_NAME,
        "count_pcre_unix_options_7ce69fcb753e8f41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ce69fcb753e8f41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ce69fcb753e8f41)]
    fn native_7ce69fcb753e8f41(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ce69fcb753e8f41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ce69fcb753e8f41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CE69FCB753E8F41,
        GROUP_NAME,
        "count_rust_unix_options_7ce69fcb753e8f41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ce69fcb753e8f41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ce69fcb753e8f41)]
    fn rust_7ce69fcb753e8f41(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ce69fcb753e8f41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ce69fcb753e8f41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CE69FCB753E8F41,
        GROUP_NAME,
        "count_rust_unix_options_7ce69fcb753e8f41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ce69fcb753e8f41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ce69fcb753e8f41)]
    fn reference_7ce69fcb753e8f41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ce69fcb753e8f41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70c29ca30bb065f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_70C29CA30BB065F6, GROUP_NAME, "count_pcre_w_70c29ca30bb065f6")]
    #[bench::empty(args = (0usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70c29ca30bb065f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70c29ca30bb065f6)]
    fn native_70c29ca30bb065f6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70c29ca30bb065f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70c29ca30bb065f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_70C29CA30BB065F6, GROUP_NAME, "count_rust_w_70c29ca30bb065f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70c29ca30bb065f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70c29ca30bb065f6)]
    fn rust_70c29ca30bb065f6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70c29ca30bb065f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70c29ca30bb065f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70C29CA30BB065F6,
        GROUP_NAME,
        "count_rust_w_70c29ca30bb065f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70c29ca30bb065f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70c29ca30bb065f6)]
    fn reference_70c29ca30bb065f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70c29ca30bb065f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6d4ae2e1c322ceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C6D4AE2E1C322CEB, GROUP_NAME, "count_pcre_w_c6d4ae2e1c322ceb")]
    #[bench::empty(args = (0usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6d4ae2e1c322ceb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6d4ae2e1c322ceb)]
    fn native_c6d4ae2e1c322ceb(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6d4ae2e1c322ceb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d4ae2e1c322ceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C6D4AE2E1C322CEB, GROUP_NAME, "count_rust_w_c6d4ae2e1c322ceb")]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d4ae2e1c322ceb)]
    fn rust_c6d4ae2e1c322ceb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d4ae2e1c322ceb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d4ae2e1c322ceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D4AE2E1C322CEB,
        GROUP_NAME,
        "count_rust_w_c6d4ae2e1c322ceb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d4ae2e1c322ceb)]
    fn reference_c6d4ae2e1c322ceb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d4ae2e1c322ceb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87af60b17b02b310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87AF60B17B02B310,
        GROUP_NAME,
        "count_pcre_pattern_87af60b17b02b310"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87af60b17b02b310)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87af60b17b02b310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87af60b17b02b310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87af60b17b02b310)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87af60b17b02b310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87af60b17b02b310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87af60b17b02b310)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87af60b17b02b310)]
    #[bench::space_run(args = (8usize), setup = setup_native_87af60b17b02b310)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87af60b17b02b310)]
    #[bench::alternating(args = (10usize), setup = setup_native_87af60b17b02b310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87af60b17b02b310)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87af60b17b02b310)]
    fn native_87af60b17b02b310(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87af60b17b02b310"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87af60b17b02b310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87AF60B17B02B310,
        GROUP_NAME,
        "count_rust_pattern_87af60b17b02b310"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87af60b17b02b310)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87af60b17b02b310)]
    fn rust_87af60b17b02b310(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87af60b17b02b310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87af60b17b02b310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87AF60B17B02B310,
        GROUP_NAME,
        "count_rust_pattern_87af60b17b02b310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87af60b17b02b310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87af60b17b02b310)]
    fn reference_87af60b17b02b310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87af60b17b02b310"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68a872fc0d9f8c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68A872FC0D9F8C7C,
        GROUP_NAME,
        "count_pcre_distccd_d_68a872fc0d9f8c7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68a872fc0d9f8c7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68a872fc0d9f8c7c)]
    fn native_68a872fc0d9f8c7c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68a872fc0d9f8c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68a872fc0d9f8c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68A872FC0D9F8C7C,
        GROUP_NAME,
        "count_rust_distccd_d_68a872fc0d9f8c7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68a872fc0d9f8c7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68a872fc0d9f8c7c)]
    fn rust_68a872fc0d9f8c7c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68a872fc0d9f8c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68a872fc0d9f8c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68A872FC0D9F8C7C,
        GROUP_NAME,
        "count_rust_distccd_d_68a872fc0d9f8c7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68a872fc0d9f8c7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68a872fc0d9f8c7c)]
    fn reference_68a872fc0d9f8c7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68a872fc0d9f8c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b06c0f3c764962ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B06C0F3C764962FF,
        GROUP_NAME,
        "count_pcre_a_z_2_b06c0f3c764962ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b06c0f3c764962ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b06c0f3c764962ff)]
    fn native_b06c0f3c764962ff(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b06c0f3c764962ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b06c0f3c764962ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B06C0F3C764962FF, GROUP_NAME, "count_rust_a_z_2_b06c0f3c764962ff")]
    #[bench::empty(args = (0usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b06c0f3c764962ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b06c0f3c764962ff)]
    fn rust_b06c0f3c764962ff(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b06c0f3c764962ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b06c0f3c764962ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B06C0F3C764962FF,
        GROUP_NAME,
        "count_rust_a_z_2_b06c0f3c764962ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b06c0f3c764962ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b06c0f3c764962ff)]
    fn reference_b06c0f3c764962ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b06c0f3c764962ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb28ad800fece82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB28AD800FECE82A,
        GROUP_NAME,
        "count_pcre_i_have_the_following_eb28ad800fece82a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb28ad800fece82a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb28ad800fece82a)]
    fn native_eb28ad800fece82a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb28ad800fece82a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb28ad800fece82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB28AD800FECE82A,
        GROUP_NAME,
        "count_rust_i_have_the_following_eb28ad800fece82a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb28ad800fece82a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb28ad800fece82a)]
    fn rust_eb28ad800fece82a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb28ad800fece82a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb28ad800fece82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB28AD800FECE82A,
        GROUP_NAME,
        "count_rust_i_have_the_following_eb28ad800fece82a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb28ad800fece82a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb28ad800fece82a)]
    fn reference_eb28ad800fece82a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb28ad800fece82a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f9c046f0bf0dce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F9C046F0BF0DCE2,
        GROUP_NAME,
        "count_rust_chg_enh_bug_new_7f9c046f0bf0dce2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f9c046f0bf0dce2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f9c046f0bf0dce2)]
    fn rust_7f9c046f0bf0dce2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f9c046f0bf0dce2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f9c046f0bf0dce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F9C046F0BF0DCE2,
        GROUP_NAME,
        "count_rust_chg_enh_bug_new_7f9c046f0bf0dce2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f9c046f0bf0dce2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f9c046f0bf0dce2)]
    fn reference_7f9c046f0bf0dce2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f9c046f0bf0dce2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa95d193f1631766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA95D193F1631766,
        GROUP_NAME,
        "count_pcre_a_plaintext_n_n_fa95d193f1631766"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa95d193f1631766)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa95d193f1631766)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa95d193f1631766)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa95d193f1631766)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa95d193f1631766)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa95d193f1631766)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa95d193f1631766)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa95d193f1631766)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa95d193f1631766)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa95d193f1631766)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa95d193f1631766)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa95d193f1631766)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa95d193f1631766)]
    fn native_fa95d193f1631766(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa95d193f1631766"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa95d193f1631766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA95D193F1631766,
        GROUP_NAME,
        "count_rust_a_plaintext_n_n_fa95d193f1631766"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa95d193f1631766)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa95d193f1631766)]
    fn rust_fa95d193f1631766(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa95d193f1631766"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa95d193f1631766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA95D193F1631766,
        GROUP_NAME,
        "count_rust_a_plaintext_n_n_fa95d193f1631766"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa95d193f1631766)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa95d193f1631766)]
    fn reference_fa95d193f1631766(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa95d193f1631766"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c40878453490e80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C40878453490E80,
        GROUP_NAME,
        "count_pcre_yaml_d_n_n_0c40878453490e80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c40878453490e80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c40878453490e80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c40878453490e80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c40878453490e80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c40878453490e80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c40878453490e80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c40878453490e80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c40878453490e80)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c40878453490e80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c40878453490e80)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c40878453490e80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c40878453490e80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c40878453490e80)]
    fn native_0c40878453490e80(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c40878453490e80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c40878453490e80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C40878453490E80,
        GROUP_NAME,
        "count_rust_yaml_d_n_n_0c40878453490e80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c40878453490e80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c40878453490e80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c40878453490e80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c40878453490e80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c40878453490e80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c40878453490e80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c40878453490e80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c40878453490e80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c40878453490e80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c40878453490e80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c40878453490e80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c40878453490e80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c40878453490e80)]
    fn rust_0c40878453490e80(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c40878453490e80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c40878453490e80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C40878453490E80,
        GROUP_NAME,
        "count_rust_yaml_d_n_n_0c40878453490e80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c40878453490e80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c40878453490e80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c40878453490e80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c40878453490e80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c40878453490e80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c40878453490e80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c40878453490e80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c40878453490e80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c40878453490e80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c40878453490e80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c40878453490e80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c40878453490e80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c40878453490e80)]
    fn reference_0c40878453490e80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c40878453490e80"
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
                criterion::BenchmarkId::new(NATIVE_AECBD9AB4CD3FEB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aecbd9ab4cd3feb2(regime);
                    bencher.iter(|| native_aecbd9ab4cd3feb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AECBD9AB4CD3FEB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aecbd9ab4cd3feb2(regime);
                    bencher.iter(|| rust_aecbd9ab4cd3feb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AECBD9AB4CD3FEB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aecbd9ab4cd3feb2(regime);
                    bencher.iter(|| reference_aecbd9ab4cd3feb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_554297F150AAB854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_554297f150aab854(regime);
                    bencher.iter(|| native_554297f150aab854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_554297F150AAB854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_554297f150aab854(regime);
                    bencher.iter(|| rust_554297f150aab854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_554297F150AAB854.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_554297f150aab854(regime);
                    bencher.iter(|| reference_554297f150aab854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DC13B3DF36F6C8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dc13b3df36f6c8a(regime);
                    bencher.iter(|| native_6dc13b3df36f6c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DC13B3DF36F6C8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6dc13b3df36f6c8a(regime);
                    bencher.iter(|| rust_6dc13b3df36f6c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DC13B3DF36F6C8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dc13b3df36f6c8a(regime);
                    bencher.iter(|| reference_6dc13b3df36f6c8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F0EF184140B9311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f0ef184140b9311(regime);
                    bencher.iter(|| native_4f0ef184140b9311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F0EF184140B9311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f0ef184140b9311(regime);
                    bencher.iter(|| rust_4f0ef184140b9311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F0EF184140B9311.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f0ef184140b9311(regime);
                    bencher.iter(|| reference_4f0ef184140b9311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6BCDF7B4731BE1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6bcdf7b4731be1e(regime);
                    bencher.iter(|| native_b6bcdf7b4731be1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6BCDF7B4731BE1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6bcdf7b4731be1e(regime);
                    bencher.iter(|| rust_b6bcdf7b4731be1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6BCDF7B4731BE1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6bcdf7b4731be1e(regime);
                    bencher.iter(|| reference_b6bcdf7b4731be1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC9E337901BCFD42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc9e337901bcfd42(regime);
                    bencher.iter(|| native_cc9e337901bcfd42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC9E337901BCFD42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc9e337901bcfd42(regime);
                    bencher.iter(|| rust_cc9e337901bcfd42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC9E337901BCFD42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc9e337901bcfd42(regime);
                    bencher.iter(|| reference_cc9e337901bcfd42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7471FB8AE361457.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7471fb8ae361457(regime);
                    bencher.iter(|| native_e7471fb8ae361457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7471FB8AE361457.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7471fb8ae361457(regime);
                    bencher.iter(|| rust_e7471fb8ae361457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7471FB8AE361457.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7471fb8ae361457(regime);
                    bencher.iter(|| reference_e7471fb8ae361457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_797B0894A0230DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_797b0894a0230dcd(regime);
                    bencher.iter(|| native_797b0894a0230dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_797B0894A0230DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_797b0894a0230dcd(regime);
                    bencher.iter(|| rust_797b0894a0230dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_797B0894A0230DCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_797b0894a0230dcd(regime);
                    bencher.iter(|| reference_797b0894a0230dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93AD3DABD44AC5FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93ad3dabd44ac5fa(regime);
                    bencher.iter(|| rust_93ad3dabd44ac5fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93AD3DABD44AC5FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93ad3dabd44ac5fa(regime);
                    bencher.iter(|| reference_93ad3dabd44ac5fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A46A273C5C6C4890.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a46a273c5c6c4890(regime);
                    bencher.iter(|| native_a46a273c5c6c4890(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A46A273C5C6C4890.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a46a273c5c6c4890(regime);
                    bencher.iter(|| rust_a46a273c5c6c4890(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A46A273C5C6C4890.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a46a273c5c6c4890(regime);
                    bencher.iter(|| reference_a46a273c5c6c4890(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E852F7519D7866C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e852f7519d7866c(regime);
                    bencher.iter(|| rust_2e852f7519d7866c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E852F7519D7866C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e852f7519d7866c(regime);
                    bencher.iter(|| reference_2e852f7519d7866c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAFB21C8A542A0E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aafb21c8a542a0e6(regime);
                    bencher.iter(|| rust_aafb21c8a542a0e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAFB21C8A542A0E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aafb21c8a542a0e6(regime);
                    bencher.iter(|| reference_aafb21c8a542a0e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_651DD1FDAE909AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_651dd1fdae909ac7(regime);
                    bencher.iter(|| native_651dd1fdae909ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_651DD1FDAE909AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_651dd1fdae909ac7(regime);
                    bencher.iter(|| rust_651dd1fdae909ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_651DD1FDAE909AC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_651dd1fdae909ac7(regime);
                    bencher.iter(|| reference_651dd1fdae909ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E6DA7B5FD9986D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e6da7b5fd9986d5(regime);
                    bencher.iter(|| rust_1e6da7b5fd9986d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E6DA7B5FD9986D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e6da7b5fd9986d5(regime);
                    bencher.iter(|| reference_1e6da7b5fd9986d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18C0D36F7325C3CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18c0d36f7325c3cb(regime);
                    bencher.iter(|| native_18c0d36f7325c3cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18C0D36F7325C3CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18c0d36f7325c3cb(regime);
                    bencher.iter(|| rust_18c0d36f7325c3cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18C0D36F7325C3CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18c0d36f7325c3cb(regime);
                    bencher.iter(|| reference_18c0d36f7325c3cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F5D20FAA3F57149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f5d20faa3f57149(regime);
                    bencher.iter(|| rust_0f5d20faa3f57149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F5D20FAA3F57149.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f5d20faa3f57149(regime);
                    bencher.iter(|| reference_0f5d20faa3f57149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4406D5D445A255FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4406d5d445a255fa(regime);
                    bencher.iter(|| rust_4406d5d445a255fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4406D5D445A255FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4406d5d445a255fa(regime);
                    bencher.iter(|| reference_4406d5d445a255fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55A5DC6521ECBC38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55a5dc6521ecbc38(regime);
                    bencher.iter(|| native_55a5dc6521ecbc38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55A5DC6521ECBC38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55a5dc6521ecbc38(regime);
                    bencher.iter(|| rust_55a5dc6521ecbc38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55A5DC6521ECBC38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55a5dc6521ecbc38(regime);
                    bencher.iter(|| reference_55a5dc6521ecbc38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49814EFBE1950B60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49814efbe1950b60(regime);
                    bencher.iter(|| rust_49814efbe1950b60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49814EFBE1950B60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49814efbe1950b60(regime);
                    bencher.iter(|| reference_49814efbe1950b60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8DEB1BB0D5648C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8deb1bb0d5648c8(regime);
                    bencher.iter(|| native_a8deb1bb0d5648c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8DEB1BB0D5648C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8deb1bb0d5648c8(regime);
                    bencher.iter(|| rust_a8deb1bb0d5648c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8DEB1BB0D5648C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8deb1bb0d5648c8(regime);
                    bencher.iter(|| reference_a8deb1bb0d5648c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F885802BD75FAD64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f885802bd75fad64(regime);
                    bencher.iter(|| native_f885802bd75fad64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F885802BD75FAD64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f885802bd75fad64(regime);
                    bencher.iter(|| rust_f885802bd75fad64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F885802BD75FAD64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f885802bd75fad64(regime);
                    bencher.iter(|| reference_f885802bd75fad64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F02ABE499843A649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f02abe499843a649(regime);
                    bencher.iter(|| native_f02abe499843a649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F02ABE499843A649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f02abe499843a649(regime);
                    bencher.iter(|| rust_f02abe499843a649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F02ABE499843A649.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f02abe499843a649(regime);
                    bencher.iter(|| reference_f02abe499843a649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CE69FCB753E8F41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ce69fcb753e8f41(regime);
                    bencher.iter(|| native_7ce69fcb753e8f41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CE69FCB753E8F41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ce69fcb753e8f41(regime);
                    bencher.iter(|| rust_7ce69fcb753e8f41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CE69FCB753E8F41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ce69fcb753e8f41(regime);
                    bencher.iter(|| reference_7ce69fcb753e8f41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70C29CA30BB065F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70c29ca30bb065f6(regime);
                    bencher.iter(|| native_70c29ca30bb065f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70C29CA30BB065F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70c29ca30bb065f6(regime);
                    bencher.iter(|| rust_70c29ca30bb065f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70C29CA30BB065F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70c29ca30bb065f6(regime);
                    bencher.iter(|| reference_70c29ca30bb065f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6D4AE2E1C322CEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6d4ae2e1c322ceb(regime);
                    bencher.iter(|| native_c6d4ae2e1c322ceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D4AE2E1C322CEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d4ae2e1c322ceb(regime);
                    bencher.iter(|| rust_c6d4ae2e1c322ceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D4AE2E1C322CEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d4ae2e1c322ceb(regime);
                    bencher.iter(|| reference_c6d4ae2e1c322ceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87AF60B17B02B310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87af60b17b02b310(regime);
                    bencher.iter(|| native_87af60b17b02b310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87AF60B17B02B310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87af60b17b02b310(regime);
                    bencher.iter(|| rust_87af60b17b02b310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87AF60B17B02B310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87af60b17b02b310(regime);
                    bencher.iter(|| reference_87af60b17b02b310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68A872FC0D9F8C7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68a872fc0d9f8c7c(regime);
                    bencher.iter(|| native_68a872fc0d9f8c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68A872FC0D9F8C7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68a872fc0d9f8c7c(regime);
                    bencher.iter(|| rust_68a872fc0d9f8c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68A872FC0D9F8C7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68a872fc0d9f8c7c(regime);
                    bencher.iter(|| reference_68a872fc0d9f8c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B06C0F3C764962FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b06c0f3c764962ff(regime);
                    bencher.iter(|| native_b06c0f3c764962ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B06C0F3C764962FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b06c0f3c764962ff(regime);
                    bencher.iter(|| rust_b06c0f3c764962ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B06C0F3C764962FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b06c0f3c764962ff(regime);
                    bencher.iter(|| reference_b06c0f3c764962ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB28AD800FECE82A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb28ad800fece82a(regime);
                    bencher.iter(|| native_eb28ad800fece82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB28AD800FECE82A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb28ad800fece82a(regime);
                    bencher.iter(|| rust_eb28ad800fece82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB28AD800FECE82A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb28ad800fece82a(regime);
                    bencher.iter(|| reference_eb28ad800fece82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F9C046F0BF0DCE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f9c046f0bf0dce2(regime);
                    bencher.iter(|| rust_7f9c046f0bf0dce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F9C046F0BF0DCE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f9c046f0bf0dce2(regime);
                    bencher.iter(|| reference_7f9c046f0bf0dce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA95D193F1631766.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa95d193f1631766(regime);
                    bencher.iter(|| native_fa95d193f1631766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA95D193F1631766.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa95d193f1631766(regime);
                    bencher.iter(|| rust_fa95d193f1631766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA95D193F1631766.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa95d193f1631766(regime);
                    bencher.iter(|| reference_fa95d193f1631766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C40878453490E80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c40878453490e80(regime);
                    bencher.iter(|| native_0c40878453490e80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C40878453490E80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c40878453490e80(regime);
                    bencher.iter(|| rust_0c40878453490e80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C40878453490E80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c40878453490e80(regime);
                    bencher.iter(|| reference_0c40878453490e80(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AECBD9AB4CD3FEB2 , RUST_AECBD9AB4CD3FEB2 , REFERENCE_AECBD9AB4CD3FEB2 , NATIVE_554297F150AAB854 , RUST_554297F150AAB854 , REFERENCE_554297F150AAB854 , NATIVE_6DC13B3DF36F6C8A , RUST_6DC13B3DF36F6C8A , REFERENCE_6DC13B3DF36F6C8A , NATIVE_4F0EF184140B9311 , RUST_4F0EF184140B9311 , REFERENCE_4F0EF184140B9311 , NATIVE_B6BCDF7B4731BE1E , RUST_B6BCDF7B4731BE1E , REFERENCE_B6BCDF7B4731BE1E , NATIVE_CC9E337901BCFD42 , RUST_CC9E337901BCFD42 , REFERENCE_CC9E337901BCFD42 , NATIVE_E7471FB8AE361457 , RUST_E7471FB8AE361457 , REFERENCE_E7471FB8AE361457 , NATIVE_797B0894A0230DCD , RUST_797B0894A0230DCD , REFERENCE_797B0894A0230DCD , RUST_93AD3DABD44AC5FA , REFERENCE_93AD3DABD44AC5FA , NATIVE_A46A273C5C6C4890 , RUST_A46A273C5C6C4890 , REFERENCE_A46A273C5C6C4890 , RUST_2E852F7519D7866C , REFERENCE_2E852F7519D7866C , RUST_AAFB21C8A542A0E6 , REFERENCE_AAFB21C8A542A0E6 , NATIVE_651DD1FDAE909AC7 , RUST_651DD1FDAE909AC7 , REFERENCE_651DD1FDAE909AC7 , RUST_1E6DA7B5FD9986D5 , REFERENCE_1E6DA7B5FD9986D5 , NATIVE_18C0D36F7325C3CB , RUST_18C0D36F7325C3CB , REFERENCE_18C0D36F7325C3CB , RUST_0F5D20FAA3F57149 , REFERENCE_0F5D20FAA3F57149 , RUST_4406D5D445A255FA , REFERENCE_4406D5D445A255FA , NATIVE_55A5DC6521ECBC38 , RUST_55A5DC6521ECBC38 , REFERENCE_55A5DC6521ECBC38 , RUST_49814EFBE1950B60 , REFERENCE_49814EFBE1950B60 , NATIVE_A8DEB1BB0D5648C8 , RUST_A8DEB1BB0D5648C8 , REFERENCE_A8DEB1BB0D5648C8 , NATIVE_F885802BD75FAD64 , RUST_F885802BD75FAD64 , REFERENCE_F885802BD75FAD64 , NATIVE_F02ABE499843A649 , RUST_F02ABE499843A649 , REFERENCE_F02ABE499843A649 , NATIVE_7CE69FCB753E8F41 , RUST_7CE69FCB753E8F41 , REFERENCE_7CE69FCB753E8F41 , NATIVE_70C29CA30BB065F6 , RUST_70C29CA30BB065F6 , REFERENCE_70C29CA30BB065F6 , NATIVE_C6D4AE2E1C322CEB , RUST_C6D4AE2E1C322CEB , REFERENCE_C6D4AE2E1C322CEB , NATIVE_87AF60B17B02B310 , RUST_87AF60B17B02B310 , REFERENCE_87AF60B17B02B310 , NATIVE_68A872FC0D9F8C7C , RUST_68A872FC0D9F8C7C , REFERENCE_68A872FC0D9F8C7C , NATIVE_B06C0F3C764962FF , RUST_B06C0F3C764962FF , REFERENCE_B06C0F3C764962FF , NATIVE_EB28AD800FECE82A , RUST_EB28AD800FECE82A , REFERENCE_EB28AD800FECE82A , RUST_7F9C046F0BF0DCE2 , REFERENCE_7F9C046F0BF0DCE2 , NATIVE_FA95D193F1631766 , RUST_FA95D193F1631766 , REFERENCE_FA95D193F1631766 , NATIVE_0C40878453490E80 , RUST_0C40878453490E80 , REFERENCE_0C40878453490E80] , } , } ,);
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
