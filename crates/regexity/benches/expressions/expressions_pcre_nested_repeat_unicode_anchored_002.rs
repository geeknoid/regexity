//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_002";
regexity::regex!(
    Native0,
    "^(?P<name>(?:\"?([^\"]*)\"?\\s)?)(?:\\s+)?(?:(?P<open><?)((?P<local>.+)@(?P<domain>[^>]+))(?P<close>>?))$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(?P<name>(?:\"?([^\"]*)\"?\\s)?)(?:\\s+)?(?:(?P<open><?)((?P<local>.+)@(?P<domain>[^>]+))(?P<close>>?))$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^([+-]?)(\\d*)(?:\\.(\\d*))?[eE]([+-]?\\d+)$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^([+-]?)(\\d*)(?:\\.(\\d*))?[eE]([+-]?\\d+)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(\\+?)(\\d*)(\\.(\\d*))?", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(\\+?)(\\d*)(\\.(\\d*))?", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\A((un)?licen[sc]e|copying)(\\.[^/]+)?\\z",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\A((un)?licen[sc]e|copying)(\\.[^/]+)?\\z",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(\"((?:[^\"]+|\\\\.)*)\"|((?:[^\\\\\\s]+|\\\\.)*))\\s*",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(\"((?:[^\"]+|\\\\.)*)\"|((?:[^\\\\\\s]+|\\\\.)*))\\s*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^([a-z\\d.-]+|\\[[a-f\\d:]+\\])(:\\d+)?\\z",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^([a-z\\d.-]+|\\[[a-f\\d:]+\\])(:\\d+)?\\z",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(\\d{2}|\\d{4})\\-[0-9]{1,2}\\-[0-9]{1,2}\\s[0-9]{1,2}:[0-9]{1,2}(?::[0-9]{1,2})?(?:\\s[AP]M)?$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(\\d{2}|\\d{4})\\-[0-9]{1,2}\\-[0-9]{1,2}\\s[0-9]{1,2}:[0-9]{1,2}(?::[0-9]{1,2})?(?:\\s[AP]M)?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(\\*|\\d+(?:-\\d+)?)(?:\\/(\\d+))?$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(\\*|\\d+(?:-\\d+)?)(?:\\/(\\d+))?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(INSERT|UPDATE).*RETURNING\\s.+(\\,\\s?.+)*$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(INSERT|UPDATE).*RETURNING\\s.+(\\,\\s?.+)*$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(env|export)(\\s+)?", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(env|export)(\\s+)?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(http|ftp)(s)?\\:\\/\\/((([a-z|0-9|\\-]{1,25})(\\.)?){2,7})($|/.*$)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(http|ftp)(s)?\\:\\/\\/((([a-z|0-9|\\-]{1,25})(\\.)?){2,7})($|/.*$)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(true|false|null|\\d+(\\.\\d+)?([eE][+-]?\\d+)?|'[^']*'|\"[^\"]*\")$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(true|false|null|\\d+(\\.\\d+)?([eE][+-]?\\d+)?|'[^']*'|\"[^\"]*\")$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^\\<(?<pri>[0-9]+)\\>(?<time>[^ ]* {1,2}[^ ]* [^ ]*) (?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^\\<(?<pri>[0-9]+)\\>(?<time>[^ ]* {1,2}[^ ]* [^ ]*) (?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[a-zA-Z][\\w\\-]*(\\.[a-zA-Z][\\w\\-]*)*",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^[a-zA-Z][\\w\\-]*(\\.[a-zA-Z][\\w\\-]*)*",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\A[a-z]\\w*(?:::[a-z]\\w*)*\\z", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\A[a-z]\\w*(?:::[a-z]\\w*)*\\z", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\A[A-Z]\\w*(?:::[A-Z]\\w*)*\\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\A[A-Z]\\w*(?:::[A-Z]\\w*)*\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^([-\\pL\\pN]+\\.)+[a-z0-9-]+$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^([-\\pL\\pN]+\\.)+[a-z0-9-]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\A((::){0,1}[A-Z]\\w*)+\\z", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\A((::){0,1}[A-Z]\\w*)+\\z", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\A((::){0,1}[a-z]\\w*)+\\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\A((::){0,1}[a-z]\\w*)+\\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[a-zA-Z0-9_\\x7f-\\xff]++$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[a-zA-Z0-9_\\x7f-\\xff]++$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[^@\\x80-\\xFF]++@", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[^@\\x80-\\xFF]++@", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*+(echo|print)\\b", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*+(echo|print)\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[^<]*+(?:<[^>]*+>[^<]*+)*+$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[^<]*+(?:<[^>]*+>[^<]*+)*+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:([a-z]++)\\|)?+([\\w-]++|\\*)?+\\.([\\w-]++)$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?:([a-z]++)\\|)?+([\\w-]++|\\*)?+\\.([\\w-]++)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:([a-z]++)\\|)?+([\\w-]++|\\*)?+#([\\w-]++)$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?:([a-z]++)\\|)?+([\\w-]++|\\*)?+#([\\w-]++)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\d+(\\.\\d+){0,}$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\d+(\\.\\d+){0,}$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\A[a-z\\d]+(-\\d+)*-?(a|b|pre)(\\d+|\\b)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\A[a-z\\d]+(-\\d+)*-?(a|b|pre)(\\d+|\\b)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\d+(\\.\\d+)?[k|m|g|t]i?b?(ytes?)?",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\d+(\\.\\d+)?[k|m|g|t]i?b?(ytes?)?",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\d+(?:\\.\\d+)?$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\d+(?:\\.\\d+)?$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\w+(?:::\\w+)?$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\w+(?:::\\w+)?$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[^\\:]+(?:::(?:[^\\:]+))?$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[^\\:]+(?:::(?:[^\\:]+))?$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\d+(?:\\.\\d+)? [A-Z]{3}$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\d+(?:\\.\\d+)? [A-Z]{3}$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9486usize,
        id: "6fcfe18eb07722a8",
        pattern: "^(?P<name>(?:\"?([^\"]*)\"?\\s)?)(?:\\s+)?(?:(?P<open><?)((?P<local>.+)@(?P<domain>[^>]+))(?P<close>>?))$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/validators/EmailValidator.php",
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
        index: 9625usize,
        id: "6ae14163236561dd",
        pattern: "^([+-]?)(\\d*)(?:\\.(\\d*))?[eE]([+-]?\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Validator/Constraints/BcMathNumberTrait.php",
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
        index: 9890usize,
        id: "5b12cbb9e339ccd0",
        pattern: "^(\\+?)(\\d*)(\\.(\\d*))?",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 6976usize,
        id: "0b470098c8b46a1f",
        pattern: "\\A((un)?licen[sc]e|copying)(\\.[^/]+)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 8735usize,
        id: "be8f4dd0d8164782",
        pattern: "^(\"((?:[^\"]+|\\\\.)*)\"|((?:[^\\\\\\s]+|\\\\.)*))\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/contrib/credential/netrc/git-credential-netrc.perl",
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
        index: 9859usize,
        id: "64ac2dd09358e0de",
        pattern: "^([a-z\\d.-]+|\\[[a-f\\d:]+\\])(:\\d+)?\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Http/SecurityHeaders.php",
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
        index: 10003usize,
        id: "f4aa3276dd1f6b55",
        pattern: "^(\\d{2}|\\d{4})\\-[0-9]{1,2}\\-[0-9]{1,2}\\s[0-9]{1,2}:[0-9]{1,2}(?::[0-9]{1,2})?(?:\\s[AP]M)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/date_helper.php",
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
        index: 9888usize,
        id: "9e94fdc3cfd39a80",
        pattern: "^(\\*|\\d+(?:-\\d+)?)(?:\\/(\\d+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Console/Scheduling/CronExpressionTimezoneConverter.php",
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
        index: 9561usize,
        id: "4dcac44866026e74",
        pattern: "^(INSERT|UPDATE).*RETURNING\\s.+(\\,\\s?.+)*$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/odbc/odbc_driver.php",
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
        index: 10134usize,
        id: "e524a311e7cc182d",
        pattern: "^(env|export)(\\s+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 10184usize,
        id: "831d02103c46eb80",
        pattern: "^(http|ftp)(s)?\\:\\/\\/((([a-z|0-9|\\-]{1,25})(\\.)?){2,7})($|/.*$)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/AttributesController.php",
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
        index: 10272usize,
        id: "3f4e61546887cb3d",
        pattern: "^(true|false|null|\\d+(\\.\\d+)?([eE][+-]?\\d+)?|'[^']*'|\"[^\"]*\")$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 11855usize,
        id: "907a6fc3d6e6cc25",
        pattern: "^\\<(?<pri>[0-9]+)\\>(?<time>[^ ]* {1,2}[^ ]* [^ ]*) (?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_syslog.rb",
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
        index: 11562usize,
        id: "384f89d91ae798ae",
        pattern: "^[a-zA-Z][\\w\\-]*(\\.[a-zA-Z][\\w\\-]*)*",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/SNMP_util.pm",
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
        index: 7167usize,
        id: "065ebea83e276c54",
        pattern: "\\A[a-z]\\w*(?:::[a-z]\\w*)*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 7108usize,
        id: "dcbb409e282999d4",
        pattern: "\\A[A-Z]\\w*(?:::[A-Z]\\w*)*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/pcore.rb",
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
        index: 9640usize,
        id: "41a95619b11a4d2b",
        pattern: "^([-\\pL\\pN]+\\.)+[a-z0-9-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 6972usize,
        id: "97e93145eaa085e5",
        pattern: "\\A((::){0,1}[A-Z]\\w*)+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 6973usize,
        id: "d5ac13303b289825",
        pattern: "\\A((::){0,1}[a-z]\\w*)+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 11536usize,
        id: "6a58ea0be5e1971c",
        pattern: "^[a-zA-Z0-9_\\x7f-\\xff]++$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/DependencyInjection/Attribute/Target.php",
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
        index: 11373usize,
        id: "f68fda16e780f5a4",
        pattern: "^[^@\\x80-\\xFF]++@",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mailer/Envelope.php",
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
        index: 12123usize,
        id: "7801b502b262c804",
        pattern: "^\\s*+(echo|print)\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/twigphp/Twig/blob/e50f9805421027b3873a1ef05989059f58fe6513/src/Compiler.php",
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
        index: 11371usize,
        id: "d4fb47b24a18c633",
        pattern: "^[^<]*+(?:<[^>]*+>[^<]*+)*+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/shortcodes.php",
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
        index: 9042usize,
        id: "1c3c0394bd9373ca",
        pattern: "^(?:([a-z]++)\\|)?+([\\w-]++|\\*)?+\\.([\\w-]++)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/CssSelector/Parser/Shortcut/ClassParser.php",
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
        index: 9041usize,
        id: "a081837671cde843",
        pattern: "^(?:([a-z]++)\\|)?+([\\w-]++|\\*)?+#([\\w-]++)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/CssSelector/Parser/Shortcut/HashParser.php",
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
        index: 11967usize,
        id: "eb1e1f48ba227528",
        pattern: "^\\d+(\\.\\d+){0,}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/tools/build/Library/Version.php",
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
        index: 7163usize,
        id: "5a91f18881c7c56f",
        pattern: "\\A[a-z\\d]+(-\\d+)*-?(a|b|pre)(\\d+|\\b)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/dsl/version.rb",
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
        index: 11965usize,
        id: "6a05b913fd41bc3d",
        pattern: "^\\d+(\\.\\d+)?[k|m|g|t]i?b?(ytes?)?",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 11963usize,
        id: "b719b8f2aa4f89aa",
        pattern: "^\\d+(?:\\.\\d+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/HeaderProcessor.php",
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
        index: 12303usize,
        id: "c4d0dfb33e7fa338",
        pattern: "^\\w+(?:::\\w+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/BladeCompiler.php",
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
        index: 11381usize,
        id: "d51b2ae757fa09e6",
        pattern: "^[^\\:]+(?:::(?:[^\\:]+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Routing/Loader/ObjectLoader.php",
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
        index: 11962usize,
        id: "d9fe44d53dcb856f",
        pattern: "^\\d+(?:\\.\\d+)? [A-Z]{3}$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/ProductExport/Validator/OpenAiProductExportValidator.php",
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
    fn setup_native_6fcfe18eb07722a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FCFE18EB07722A8,
        GROUP_NAME,
        "count_pcre_p_name_s_s_6fcfe18eb07722a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fcfe18eb07722a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fcfe18eb07722a8)]
    fn native_6fcfe18eb07722a8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fcfe18eb07722a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fcfe18eb07722a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FCFE18EB07722A8,
        GROUP_NAME,
        "count_rust_p_name_s_s_6fcfe18eb07722a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fcfe18eb07722a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fcfe18eb07722a8)]
    fn rust_6fcfe18eb07722a8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fcfe18eb07722a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fcfe18eb07722a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FCFE18EB07722A8,
        GROUP_NAME,
        "count_rust_p_name_s_s_6fcfe18eb07722a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fcfe18eb07722a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fcfe18eb07722a8)]
    fn reference_6fcfe18eb07722a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fcfe18eb07722a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ae14163236561dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6AE14163236561DD,
        GROUP_NAME,
        "count_pcre_d_d_ee_d_6ae14163236561dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ae14163236561dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ae14163236561dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ae14163236561dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ae14163236561dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ae14163236561dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ae14163236561dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ae14163236561dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ae14163236561dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ae14163236561dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ae14163236561dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ae14163236561dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ae14163236561dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ae14163236561dd)]
    fn native_6ae14163236561dd(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ae14163236561dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ae14163236561dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AE14163236561DD,
        GROUP_NAME,
        "count_rust_d_d_ee_d_6ae14163236561dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ae14163236561dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ae14163236561dd)]
    fn rust_6ae14163236561dd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ae14163236561dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ae14163236561dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AE14163236561DD,
        GROUP_NAME,
        "count_rust_d_d_ee_d_6ae14163236561dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ae14163236561dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ae14163236561dd)]
    fn reference_6ae14163236561dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ae14163236561dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b12cbb9e339ccd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5B12CBB9E339CCD0, GROUP_NAME, "count_pcre_d_d_5b12cbb9e339ccd0")]
    #[bench::empty(args = (0usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b12cbb9e339ccd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b12cbb9e339ccd0)]
    fn native_5b12cbb9e339ccd0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b12cbb9e339ccd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b12cbb9e339ccd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B12CBB9E339CCD0, GROUP_NAME, "count_rust_d_d_5b12cbb9e339ccd0")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b12cbb9e339ccd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b12cbb9e339ccd0)]
    fn rust_5b12cbb9e339ccd0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b12cbb9e339ccd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b12cbb9e339ccd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B12CBB9E339CCD0,
        GROUP_NAME,
        "count_rust_d_d_5b12cbb9e339ccd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b12cbb9e339ccd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b12cbb9e339ccd0)]
    fn reference_5b12cbb9e339ccd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b12cbb9e339ccd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b470098c8b46a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B470098C8B46A1F,
        GROUP_NAME,
        "count_pcre_a_un_licen_sc_0b470098c8b46a1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b470098c8b46a1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b470098c8b46a1f)]
    fn native_0b470098c8b46a1f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b470098c8b46a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b470098c8b46a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B470098C8B46A1F,
        GROUP_NAME,
        "count_rust_a_un_licen_sc_0b470098c8b46a1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b470098c8b46a1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b470098c8b46a1f)]
    fn rust_0b470098c8b46a1f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b470098c8b46a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b470098c8b46a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B470098C8B46A1F,
        GROUP_NAME,
        "count_rust_a_un_licen_sc_0b470098c8b46a1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b470098c8b46a1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b470098c8b46a1f)]
    fn reference_0b470098c8b46a1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b470098c8b46a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be8f4dd0d8164782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE8F4DD0D8164782, GROUP_NAME, "count_rust_s_s_be8f4dd0d8164782")]
    #[bench::empty(args = (0usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be8f4dd0d8164782)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be8f4dd0d8164782)]
    fn rust_be8f4dd0d8164782(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be8f4dd0d8164782"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be8f4dd0d8164782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE8F4DD0D8164782,
        GROUP_NAME,
        "count_rust_s_s_be8f4dd0d8164782"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be8f4dd0d8164782)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be8f4dd0d8164782)]
    fn reference_be8f4dd0d8164782(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be8f4dd0d8164782"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64ac2dd09358e0de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64AC2DD09358E0DE,
        GROUP_NAME,
        "count_pcre_a_z_d_a_64ac2dd09358e0de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::space_run(args = (8usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::alternating(args = (10usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64ac2dd09358e0de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64ac2dd09358e0de)]
    fn native_64ac2dd09358e0de(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64ac2dd09358e0de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64ac2dd09358e0de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64AC2DD09358E0DE,
        GROUP_NAME,
        "count_rust_a_z_d_a_64ac2dd09358e0de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64ac2dd09358e0de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64ac2dd09358e0de)]
    fn rust_64ac2dd09358e0de(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64ac2dd09358e0de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64ac2dd09358e0de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64AC2DD09358E0DE,
        GROUP_NAME,
        "count_rust_a_z_d_a_64ac2dd09358e0de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64ac2dd09358e0de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64ac2dd09358e0de)]
    fn reference_64ac2dd09358e0de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64ac2dd09358e0de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4aa3276dd1f6b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4AA3276DD1F6B55,
        GROUP_NAME,
        "count_pcre_d_2_d_4_f4aa3276dd1f6b55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4aa3276dd1f6b55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4aa3276dd1f6b55)]
    fn native_f4aa3276dd1f6b55(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4aa3276dd1f6b55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4aa3276dd1f6b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4AA3276DD1F6B55,
        GROUP_NAME,
        "count_rust_d_2_d_4_f4aa3276dd1f6b55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4aa3276dd1f6b55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4aa3276dd1f6b55)]
    fn rust_f4aa3276dd1f6b55(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4aa3276dd1f6b55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4aa3276dd1f6b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4AA3276DD1F6B55,
        GROUP_NAME,
        "count_rust_d_2_d_4_f4aa3276dd1f6b55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4aa3276dd1f6b55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4aa3276dd1f6b55)]
    fn reference_f4aa3276dd1f6b55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4aa3276dd1f6b55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e94fdc3cfd39a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E94FDC3CFD39A80,
        GROUP_NAME,
        "count_pcre_d_d_d_9e94fdc3cfd39a80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e94fdc3cfd39a80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e94fdc3cfd39a80)]
    fn native_9e94fdc3cfd39a80(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e94fdc3cfd39a80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e94fdc3cfd39a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9E94FDC3CFD39A80, GROUP_NAME, "count_rust_d_d_d_9e94fdc3cfd39a80")]
    #[bench::empty(args = (0usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e94fdc3cfd39a80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e94fdc3cfd39a80)]
    fn rust_9e94fdc3cfd39a80(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e94fdc3cfd39a80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e94fdc3cfd39a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E94FDC3CFD39A80,
        GROUP_NAME,
        "count_rust_d_d_d_9e94fdc3cfd39a80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e94fdc3cfd39a80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e94fdc3cfd39a80)]
    fn reference_9e94fdc3cfd39a80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e94fdc3cfd39a80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4dcac44866026e74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DCAC44866026E74,
        GROUP_NAME,
        "count_pcre_insert_update_returning_s_4dcac44866026e74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4dcac44866026e74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4dcac44866026e74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4dcac44866026e74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4dcac44866026e74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4dcac44866026e74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4dcac44866026e74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4dcac44866026e74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4dcac44866026e74)]
    #[bench::space_run(args = (8usize), setup = setup_native_4dcac44866026e74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4dcac44866026e74)]
    #[bench::alternating(args = (10usize), setup = setup_native_4dcac44866026e74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4dcac44866026e74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4dcac44866026e74)]
    fn native_4dcac44866026e74(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4dcac44866026e74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dcac44866026e74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DCAC44866026E74,
        GROUP_NAME,
        "count_rust_insert_update_returning_s_4dcac44866026e74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dcac44866026e74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dcac44866026e74)]
    fn rust_4dcac44866026e74(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dcac44866026e74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dcac44866026e74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DCAC44866026E74,
        GROUP_NAME,
        "count_rust_insert_update_returning_s_4dcac44866026e74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dcac44866026e74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dcac44866026e74)]
    fn reference_4dcac44866026e74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dcac44866026e74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e524a311e7cc182d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E524A311E7CC182D,
        GROUP_NAME,
        "count_pcre_env_export_s_e524a311e7cc182d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e524a311e7cc182d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e524a311e7cc182d)]
    fn native_e524a311e7cc182d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e524a311e7cc182d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e524a311e7cc182d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E524A311E7CC182D,
        GROUP_NAME,
        "count_rust_env_export_s_e524a311e7cc182d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e524a311e7cc182d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e524a311e7cc182d)]
    fn rust_e524a311e7cc182d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e524a311e7cc182d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e524a311e7cc182d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E524A311E7CC182D,
        GROUP_NAME,
        "count_rust_env_export_s_e524a311e7cc182d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e524a311e7cc182d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e524a311e7cc182d)]
    fn reference_e524a311e7cc182d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e524a311e7cc182d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_831d02103c46eb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_831D02103C46EB80,
        GROUP_NAME,
        "count_pcre_http_ftp_s_a_831d02103c46eb80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_831d02103c46eb80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_831d02103c46eb80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_831d02103c46eb80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_831d02103c46eb80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_831d02103c46eb80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_831d02103c46eb80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_831d02103c46eb80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_831d02103c46eb80)]
    #[bench::space_run(args = (8usize), setup = setup_native_831d02103c46eb80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_831d02103c46eb80)]
    #[bench::alternating(args = (10usize), setup = setup_native_831d02103c46eb80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_831d02103c46eb80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_831d02103c46eb80)]
    fn native_831d02103c46eb80(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_831d02103c46eb80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_831d02103c46eb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_831D02103C46EB80,
        GROUP_NAME,
        "count_rust_http_ftp_s_a_831d02103c46eb80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_831d02103c46eb80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_831d02103c46eb80)]
    fn rust_831d02103c46eb80(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_831d02103c46eb80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_831d02103c46eb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_831D02103C46EB80,
        GROUP_NAME,
        "count_rust_http_ftp_s_a_831d02103c46eb80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_831d02103c46eb80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_831d02103c46eb80)]
    fn reference_831d02103c46eb80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_831d02103c46eb80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f4e61546887cb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F4E61546887CB3D,
        GROUP_NAME,
        "count_pcre_true_false_null_d_3f4e61546887cb3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f4e61546887cb3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f4e61546887cb3d)]
    fn native_3f4e61546887cb3d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f4e61546887cb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f4e61546887cb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F4E61546887CB3D,
        GROUP_NAME,
        "count_rust_true_false_null_d_3f4e61546887cb3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f4e61546887cb3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f4e61546887cb3d)]
    fn rust_3f4e61546887cb3d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f4e61546887cb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f4e61546887cb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F4E61546887CB3D,
        GROUP_NAME,
        "count_rust_true_false_null_d_3f4e61546887cb3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f4e61546887cb3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f4e61546887cb3d)]
    fn reference_3f4e61546887cb3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f4e61546887cb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_907a6fc3d6e6cc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_907A6FC3D6E6CC25,
        GROUP_NAME,
        "count_pcre_pri_0_9_time_907a6fc3d6e6cc25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::space_run(args = (8usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::alternating(args = (10usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_907a6fc3d6e6cc25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_907a6fc3d6e6cc25)]
    fn native_907a6fc3d6e6cc25(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_907a6fc3d6e6cc25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_907a6fc3d6e6cc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_907A6FC3D6E6CC25,
        GROUP_NAME,
        "count_rust_pri_0_9_time_907a6fc3d6e6cc25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_907a6fc3d6e6cc25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_907a6fc3d6e6cc25)]
    fn rust_907a6fc3d6e6cc25(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_907a6fc3d6e6cc25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_907a6fc3d6e6cc25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_907A6FC3D6E6CC25,
        GROUP_NAME,
        "count_rust_pri_0_9_time_907a6fc3d6e6cc25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_907a6fc3d6e6cc25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_907a6fc3d6e6cc25)]
    fn reference_907a6fc3d6e6cc25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_907a6fc3d6e6cc25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_384f89d91ae798ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_384F89D91AE798AE,
        GROUP_NAME,
        "count_rust_a_za_z_w_384f89d91ae798ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_384f89d91ae798ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_384f89d91ae798ae)]
    fn rust_384f89d91ae798ae(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_384f89d91ae798ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_384f89d91ae798ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_384F89D91AE798AE,
        GROUP_NAME,
        "count_rust_a_za_z_w_384f89d91ae798ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_384f89d91ae798ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_384f89d91ae798ae)]
    fn reference_384f89d91ae798ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_384f89d91ae798ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_065ebea83e276c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_065EBEA83E276C54,
        GROUP_NAME,
        "count_rust_a_a_z_w_065ebea83e276c54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_065ebea83e276c54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_065ebea83e276c54)]
    fn rust_065ebea83e276c54(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_065ebea83e276c54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_065ebea83e276c54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_065EBEA83E276C54,
        GROUP_NAME,
        "count_rust_a_a_z_w_065ebea83e276c54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_065ebea83e276c54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_065ebea83e276c54)]
    fn reference_065ebea83e276c54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_065ebea83e276c54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcbb409e282999d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCBB409E282999D4,
        GROUP_NAME,
        "count_rust_a_a_z_w_dcbb409e282999d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcbb409e282999d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcbb409e282999d4)]
    fn rust_dcbb409e282999d4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcbb409e282999d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcbb409e282999d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCBB409E282999D4,
        GROUP_NAME,
        "count_rust_a_a_z_w_dcbb409e282999d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcbb409e282999d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcbb409e282999d4)]
    fn reference_dcbb409e282999d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcbb409e282999d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41a95619b11a4d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41A95619B11A4D2B,
        GROUP_NAME,
        "count_pcre_pl_pn_a_z0_41a95619b11a4d2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41a95619b11a4d2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41a95619b11a4d2b)]
    fn native_41a95619b11a4d2b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41a95619b11a4d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41a95619b11a4d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41A95619B11A4D2B,
        GROUP_NAME,
        "count_rust_pl_pn_a_z0_41a95619b11a4d2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41a95619b11a4d2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41a95619b11a4d2b)]
    fn rust_41a95619b11a4d2b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41a95619b11a4d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41a95619b11a4d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41A95619B11A4D2B,
        GROUP_NAME,
        "count_rust_pl_pn_a_z0_41a95619b11a4d2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41a95619b11a4d2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41a95619b11a4d2b)]
    fn reference_41a95619b11a4d2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41a95619b11a4d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97e93145eaa085e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97E93145EAA085E5,
        GROUP_NAME,
        "count_rust_a_0_1_a_97e93145eaa085e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97e93145eaa085e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97e93145eaa085e5)]
    fn rust_97e93145eaa085e5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97e93145eaa085e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97e93145eaa085e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97E93145EAA085E5,
        GROUP_NAME,
        "count_rust_a_0_1_a_97e93145eaa085e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97e93145eaa085e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97e93145eaa085e5)]
    fn reference_97e93145eaa085e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97e93145eaa085e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5ac13303b289825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5AC13303B289825,
        GROUP_NAME,
        "count_rust_a_0_1_a_d5ac13303b289825"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5ac13303b289825)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5ac13303b289825)]
    fn rust_d5ac13303b289825(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5ac13303b289825"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5ac13303b289825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5AC13303B289825,
        GROUP_NAME,
        "count_rust_a_0_1_a_d5ac13303b289825"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5ac13303b289825)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5ac13303b289825)]
    fn reference_d5ac13303b289825(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5ac13303b289825"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a58ea0be5e1971c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A58EA0BE5E1971C,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_6a58ea0be5e1971c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a58ea0be5e1971c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a58ea0be5e1971c)]
    fn native_6a58ea0be5e1971c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a58ea0be5e1971c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a58ea0be5e1971c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A58EA0BE5E1971C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6a58ea0be5e1971c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a58ea0be5e1971c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a58ea0be5e1971c)]
    fn rust_6a58ea0be5e1971c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a58ea0be5e1971c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a58ea0be5e1971c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A58EA0BE5E1971C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6a58ea0be5e1971c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a58ea0be5e1971c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a58ea0be5e1971c)]
    fn reference_6a58ea0be5e1971c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a58ea0be5e1971c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f68fda16e780f5a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F68FDA16E780F5A4,
        GROUP_NAME,
        "count_pcre_x80_xff_f68fda16e780f5a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f68fda16e780f5a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f68fda16e780f5a4)]
    fn native_f68fda16e780f5a4(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f68fda16e780f5a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f68fda16e780f5a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F68FDA16E780F5A4,
        GROUP_NAME,
        "count_rust_x80_xff_f68fda16e780f5a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f68fda16e780f5a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f68fda16e780f5a4)]
    fn rust_f68fda16e780f5a4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f68fda16e780f5a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f68fda16e780f5a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F68FDA16E780F5A4,
        GROUP_NAME,
        "count_rust_x80_xff_f68fda16e780f5a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f68fda16e780f5a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f68fda16e780f5a4)]
    fn reference_f68fda16e780f5a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f68fda16e780f5a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7801b502b262c804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7801B502B262C804,
        GROUP_NAME,
        "count_pcre_s_echo_print_b_7801b502b262c804"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7801b502b262c804)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7801b502b262c804)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7801b502b262c804)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7801b502b262c804)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7801b502b262c804)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7801b502b262c804)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7801b502b262c804)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7801b502b262c804)]
    #[bench::space_run(args = (8usize), setup = setup_native_7801b502b262c804)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7801b502b262c804)]
    #[bench::alternating(args = (10usize), setup = setup_native_7801b502b262c804)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7801b502b262c804)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7801b502b262c804)]
    fn native_7801b502b262c804(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7801b502b262c804"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7801b502b262c804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7801B502B262C804,
        GROUP_NAME,
        "count_rust_s_echo_print_b_7801b502b262c804"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7801b502b262c804)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7801b502b262c804)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7801b502b262c804)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7801b502b262c804)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7801b502b262c804)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7801b502b262c804)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7801b502b262c804)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7801b502b262c804)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7801b502b262c804)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7801b502b262c804)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7801b502b262c804)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7801b502b262c804)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7801b502b262c804)]
    fn rust_7801b502b262c804(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7801b502b262c804"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7801b502b262c804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7801B502B262C804,
        GROUP_NAME,
        "count_rust_s_echo_print_b_7801b502b262c804"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7801b502b262c804)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7801b502b262c804)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7801b502b262c804)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7801b502b262c804)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7801b502b262c804)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7801b502b262c804)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7801b502b262c804)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7801b502b262c804)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7801b502b262c804)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7801b502b262c804)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7801b502b262c804)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7801b502b262c804)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7801b502b262c804)]
    fn reference_7801b502b262c804(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7801b502b262c804"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4fb47b24a18c633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4FB47B24A18C633,
        GROUP_NAME,
        "count_pcre_pattern_d4fb47b24a18c633"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4fb47b24a18c633)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4fb47b24a18c633)]
    fn native_d4fb47b24a18c633(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4fb47b24a18c633"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4fb47b24a18c633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4FB47B24A18C633,
        GROUP_NAME,
        "count_rust_pattern_d4fb47b24a18c633"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4fb47b24a18c633)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4fb47b24a18c633)]
    fn rust_d4fb47b24a18c633(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4fb47b24a18c633"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4fb47b24a18c633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4FB47B24A18C633,
        GROUP_NAME,
        "count_rust_pattern_d4fb47b24a18c633"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4fb47b24a18c633)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4fb47b24a18c633)]
    fn reference_d4fb47b24a18c633(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4fb47b24a18c633"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c3c0394bd9373ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C3C0394BD9373CA,
        GROUP_NAME,
        "count_pcre_a_z_w_w_1c3c0394bd9373ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c3c0394bd9373ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c3c0394bd9373ca)]
    fn native_1c3c0394bd9373ca(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c3c0394bd9373ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c3c0394bd9373ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C3C0394BD9373CA,
        GROUP_NAME,
        "count_rust_a_z_w_w_1c3c0394bd9373ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c3c0394bd9373ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c3c0394bd9373ca)]
    fn rust_1c3c0394bd9373ca(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c3c0394bd9373ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c3c0394bd9373ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C3C0394BD9373CA,
        GROUP_NAME,
        "count_rust_a_z_w_w_1c3c0394bd9373ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c3c0394bd9373ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c3c0394bd9373ca)]
    fn reference_1c3c0394bd9373ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c3c0394bd9373ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a081837671cde843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A081837671CDE843,
        GROUP_NAME,
        "count_pcre_a_z_w_w_a081837671cde843"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a081837671cde843)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a081837671cde843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a081837671cde843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a081837671cde843)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a081837671cde843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a081837671cde843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a081837671cde843)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a081837671cde843)]
    #[bench::space_run(args = (8usize), setup = setup_native_a081837671cde843)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a081837671cde843)]
    #[bench::alternating(args = (10usize), setup = setup_native_a081837671cde843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a081837671cde843)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a081837671cde843)]
    fn native_a081837671cde843(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a081837671cde843"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a081837671cde843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A081837671CDE843,
        GROUP_NAME,
        "count_rust_a_z_w_w_a081837671cde843"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a081837671cde843)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a081837671cde843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a081837671cde843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a081837671cde843)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a081837671cde843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a081837671cde843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a081837671cde843)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a081837671cde843)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a081837671cde843)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a081837671cde843)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a081837671cde843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a081837671cde843)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a081837671cde843)]
    fn rust_a081837671cde843(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a081837671cde843"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a081837671cde843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A081837671CDE843,
        GROUP_NAME,
        "count_rust_a_z_w_w_a081837671cde843"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a081837671cde843)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a081837671cde843)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a081837671cde843)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a081837671cde843)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a081837671cde843)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a081837671cde843)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a081837671cde843)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a081837671cde843)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a081837671cde843)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a081837671cde843)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a081837671cde843)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a081837671cde843)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a081837671cde843)]
    fn reference_a081837671cde843(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a081837671cde843"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb1e1f48ba227528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB1E1F48BA227528,
        GROUP_NAME,
        "count_pcre_d_d_0_eb1e1f48ba227528"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb1e1f48ba227528)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb1e1f48ba227528)]
    fn native_eb1e1f48ba227528(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb1e1f48ba227528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb1e1f48ba227528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB1E1F48BA227528, GROUP_NAME, "count_rust_d_d_0_eb1e1f48ba227528")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb1e1f48ba227528)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb1e1f48ba227528)]
    fn rust_eb1e1f48ba227528(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb1e1f48ba227528"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb1e1f48ba227528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB1E1F48BA227528,
        GROUP_NAME,
        "count_rust_d_d_0_eb1e1f48ba227528"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb1e1f48ba227528)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb1e1f48ba227528)]
    fn reference_eb1e1f48ba227528(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb1e1f48ba227528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a91f18881c7c56f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A91F18881C7C56F,
        GROUP_NAME,
        "count_rust_a_a_z_d_5a91f18881c7c56f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a91f18881c7c56f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a91f18881c7c56f)]
    fn rust_5a91f18881c7c56f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a91f18881c7c56f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a91f18881c7c56f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A91F18881C7C56F,
        GROUP_NAME,
        "count_rust_a_a_z_d_5a91f18881c7c56f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a91f18881c7c56f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a91f18881c7c56f)]
    fn reference_5a91f18881c7c56f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a91f18881c7c56f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a05b913fd41bc3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A05B913FD41BC3D,
        GROUP_NAME,
        "count_pcre_d_d_k_m_6a05b913fd41bc3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a05b913fd41bc3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a05b913fd41bc3d)]
    fn native_6a05b913fd41bc3d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a05b913fd41bc3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a05b913fd41bc3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A05B913FD41BC3D,
        GROUP_NAME,
        "count_rust_d_d_k_m_6a05b913fd41bc3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a05b913fd41bc3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a05b913fd41bc3d)]
    fn rust_6a05b913fd41bc3d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a05b913fd41bc3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a05b913fd41bc3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A05B913FD41BC3D,
        GROUP_NAME,
        "count_rust_d_d_k_m_6a05b913fd41bc3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a05b913fd41bc3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a05b913fd41bc3d)]
    fn reference_6a05b913fd41bc3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a05b913fd41bc3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b719b8f2aa4f89aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B719B8F2AA4F89AA, GROUP_NAME, "count_pcre_d_d_b719b8f2aa4f89aa")]
    #[bench::empty(args = (0usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b719b8f2aa4f89aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b719b8f2aa4f89aa)]
    fn native_b719b8f2aa4f89aa(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b719b8f2aa4f89aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b719b8f2aa4f89aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B719B8F2AA4F89AA, GROUP_NAME, "count_rust_d_d_b719b8f2aa4f89aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b719b8f2aa4f89aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b719b8f2aa4f89aa)]
    fn rust_b719b8f2aa4f89aa(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b719b8f2aa4f89aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b719b8f2aa4f89aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B719B8F2AA4F89AA,
        GROUP_NAME,
        "count_rust_d_d_b719b8f2aa4f89aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b719b8f2aa4f89aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b719b8f2aa4f89aa)]
    fn reference_b719b8f2aa4f89aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b719b8f2aa4f89aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4d0dfb33e7fa338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C4D0DFB33E7FA338, GROUP_NAME, "count_pcre_w_w_c4d0dfb33e7fa338")]
    #[bench::empty(args = (0usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4d0dfb33e7fa338)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4d0dfb33e7fa338)]
    fn native_c4d0dfb33e7fa338(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4d0dfb33e7fa338"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4d0dfb33e7fa338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C4D0DFB33E7FA338, GROUP_NAME, "count_rust_w_w_c4d0dfb33e7fa338")]
    #[bench::empty(args = (0usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4d0dfb33e7fa338)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4d0dfb33e7fa338)]
    fn rust_c4d0dfb33e7fa338(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4d0dfb33e7fa338"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4d0dfb33e7fa338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4D0DFB33E7FA338,
        GROUP_NAME,
        "count_rust_w_w_c4d0dfb33e7fa338"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4d0dfb33e7fa338)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4d0dfb33e7fa338)]
    fn reference_c4d0dfb33e7fa338(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4d0dfb33e7fa338"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d51b2ae757fa09e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D51B2AE757FA09E6,
        GROUP_NAME,
        "count_pcre_pattern_d51b2ae757fa09e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d51b2ae757fa09e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d51b2ae757fa09e6)]
    fn native_d51b2ae757fa09e6(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d51b2ae757fa09e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d51b2ae757fa09e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D51B2AE757FA09E6,
        GROUP_NAME,
        "count_rust_pattern_d51b2ae757fa09e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d51b2ae757fa09e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d51b2ae757fa09e6)]
    fn rust_d51b2ae757fa09e6(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d51b2ae757fa09e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d51b2ae757fa09e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D51B2AE757FA09E6,
        GROUP_NAME,
        "count_rust_pattern_d51b2ae757fa09e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d51b2ae757fa09e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d51b2ae757fa09e6)]
    fn reference_d51b2ae757fa09e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d51b2ae757fa09e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9fe44d53dcb856f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9FE44D53DCB856F,
        GROUP_NAME,
        "count_pcre_d_d_a_z_d9fe44d53dcb856f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9fe44d53dcb856f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9fe44d53dcb856f)]
    fn native_d9fe44d53dcb856f(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9fe44d53dcb856f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9fe44d53dcb856f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9FE44D53DCB856F,
        GROUP_NAME,
        "count_rust_d_d_a_z_d9fe44d53dcb856f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9fe44d53dcb856f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9fe44d53dcb856f)]
    fn rust_d9fe44d53dcb856f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9fe44d53dcb856f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9fe44d53dcb856f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9FE44D53DCB856F,
        GROUP_NAME,
        "count_rust_d_d_a_z_d9fe44d53dcb856f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9fe44d53dcb856f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9fe44d53dcb856f)]
    fn reference_d9fe44d53dcb856f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9fe44d53dcb856f"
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
                criterion::BenchmarkId::new(NATIVE_6FCFE18EB07722A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fcfe18eb07722a8(regime);
                    bencher.iter(|| native_6fcfe18eb07722a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FCFE18EB07722A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fcfe18eb07722a8(regime);
                    bencher.iter(|| rust_6fcfe18eb07722a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FCFE18EB07722A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fcfe18eb07722a8(regime);
                    bencher.iter(|| reference_6fcfe18eb07722a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6AE14163236561DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ae14163236561dd(regime);
                    bencher.iter(|| native_6ae14163236561dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AE14163236561DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ae14163236561dd(regime);
                    bencher.iter(|| rust_6ae14163236561dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AE14163236561DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ae14163236561dd(regime);
                    bencher.iter(|| reference_6ae14163236561dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B12CBB9E339CCD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b12cbb9e339ccd0(regime);
                    bencher.iter(|| native_5b12cbb9e339ccd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B12CBB9E339CCD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b12cbb9e339ccd0(regime);
                    bencher.iter(|| rust_5b12cbb9e339ccd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B12CBB9E339CCD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b12cbb9e339ccd0(regime);
                    bencher.iter(|| reference_5b12cbb9e339ccd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B470098C8B46A1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b470098c8b46a1f(regime);
                    bencher.iter(|| native_0b470098c8b46a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B470098C8B46A1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b470098c8b46a1f(regime);
                    bencher.iter(|| rust_0b470098c8b46a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B470098C8B46A1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b470098c8b46a1f(regime);
                    bencher.iter(|| reference_0b470098c8b46a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE8F4DD0D8164782.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be8f4dd0d8164782(regime);
                    bencher.iter(|| rust_be8f4dd0d8164782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE8F4DD0D8164782.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be8f4dd0d8164782(regime);
                    bencher.iter(|| reference_be8f4dd0d8164782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64AC2DD09358E0DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64ac2dd09358e0de(regime);
                    bencher.iter(|| native_64ac2dd09358e0de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64AC2DD09358E0DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64ac2dd09358e0de(regime);
                    bencher.iter(|| rust_64ac2dd09358e0de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64AC2DD09358E0DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64ac2dd09358e0de(regime);
                    bencher.iter(|| reference_64ac2dd09358e0de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4AA3276DD1F6B55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4aa3276dd1f6b55(regime);
                    bencher.iter(|| native_f4aa3276dd1f6b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4AA3276DD1F6B55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4aa3276dd1f6b55(regime);
                    bencher.iter(|| rust_f4aa3276dd1f6b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4AA3276DD1F6B55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4aa3276dd1f6b55(regime);
                    bencher.iter(|| reference_f4aa3276dd1f6b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E94FDC3CFD39A80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e94fdc3cfd39a80(regime);
                    bencher.iter(|| native_9e94fdc3cfd39a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E94FDC3CFD39A80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e94fdc3cfd39a80(regime);
                    bencher.iter(|| rust_9e94fdc3cfd39a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E94FDC3CFD39A80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e94fdc3cfd39a80(regime);
                    bencher.iter(|| reference_9e94fdc3cfd39a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DCAC44866026E74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4dcac44866026e74(regime);
                    bencher.iter(|| native_4dcac44866026e74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DCAC44866026E74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dcac44866026e74(regime);
                    bencher.iter(|| rust_4dcac44866026e74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DCAC44866026E74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dcac44866026e74(regime);
                    bencher.iter(|| reference_4dcac44866026e74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E524A311E7CC182D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e524a311e7cc182d(regime);
                    bencher.iter(|| native_e524a311e7cc182d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E524A311E7CC182D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e524a311e7cc182d(regime);
                    bencher.iter(|| rust_e524a311e7cc182d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E524A311E7CC182D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e524a311e7cc182d(regime);
                    bencher.iter(|| reference_e524a311e7cc182d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_831D02103C46EB80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_831d02103c46eb80(regime);
                    bencher.iter(|| native_831d02103c46eb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_831D02103C46EB80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_831d02103c46eb80(regime);
                    bencher.iter(|| rust_831d02103c46eb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_831D02103C46EB80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_831d02103c46eb80(regime);
                    bencher.iter(|| reference_831d02103c46eb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F4E61546887CB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f4e61546887cb3d(regime);
                    bencher.iter(|| native_3f4e61546887cb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F4E61546887CB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f4e61546887cb3d(regime);
                    bencher.iter(|| rust_3f4e61546887cb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F4E61546887CB3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f4e61546887cb3d(regime);
                    bencher.iter(|| reference_3f4e61546887cb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_907A6FC3D6E6CC25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_907a6fc3d6e6cc25(regime);
                    bencher.iter(|| native_907a6fc3d6e6cc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_907A6FC3D6E6CC25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_907a6fc3d6e6cc25(regime);
                    bencher.iter(|| rust_907a6fc3d6e6cc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_907A6FC3D6E6CC25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_907a6fc3d6e6cc25(regime);
                    bencher.iter(|| reference_907a6fc3d6e6cc25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_384F89D91AE798AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_384f89d91ae798ae(regime);
                    bencher.iter(|| rust_384f89d91ae798ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_384F89D91AE798AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_384f89d91ae798ae(regime);
                    bencher.iter(|| reference_384f89d91ae798ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_065EBEA83E276C54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_065ebea83e276c54(regime);
                    bencher.iter(|| rust_065ebea83e276c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_065EBEA83E276C54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_065ebea83e276c54(regime);
                    bencher.iter(|| reference_065ebea83e276c54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCBB409E282999D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcbb409e282999d4(regime);
                    bencher.iter(|| rust_dcbb409e282999d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCBB409E282999D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcbb409e282999d4(regime);
                    bencher.iter(|| reference_dcbb409e282999d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41A95619B11A4D2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41a95619b11a4d2b(regime);
                    bencher.iter(|| native_41a95619b11a4d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41A95619B11A4D2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41a95619b11a4d2b(regime);
                    bencher.iter(|| rust_41a95619b11a4d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41A95619B11A4D2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41a95619b11a4d2b(regime);
                    bencher.iter(|| reference_41a95619b11a4d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97E93145EAA085E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97e93145eaa085e5(regime);
                    bencher.iter(|| rust_97e93145eaa085e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97E93145EAA085E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97e93145eaa085e5(regime);
                    bencher.iter(|| reference_97e93145eaa085e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5AC13303B289825.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5ac13303b289825(regime);
                    bencher.iter(|| rust_d5ac13303b289825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5AC13303B289825.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5ac13303b289825(regime);
                    bencher.iter(|| reference_d5ac13303b289825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A58EA0BE5E1971C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a58ea0be5e1971c(regime);
                    bencher.iter(|| native_6a58ea0be5e1971c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A58EA0BE5E1971C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a58ea0be5e1971c(regime);
                    bencher.iter(|| rust_6a58ea0be5e1971c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A58EA0BE5E1971C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a58ea0be5e1971c(regime);
                    bencher.iter(|| reference_6a58ea0be5e1971c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F68FDA16E780F5A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f68fda16e780f5a4(regime);
                    bencher.iter(|| native_f68fda16e780f5a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F68FDA16E780F5A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f68fda16e780f5a4(regime);
                    bencher.iter(|| rust_f68fda16e780f5a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F68FDA16E780F5A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f68fda16e780f5a4(regime);
                    bencher.iter(|| reference_f68fda16e780f5a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7801B502B262C804.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7801b502b262c804(regime);
                    bencher.iter(|| native_7801b502b262c804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7801B502B262C804.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7801b502b262c804(regime);
                    bencher.iter(|| rust_7801b502b262c804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7801B502B262C804.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7801b502b262c804(regime);
                    bencher.iter(|| reference_7801b502b262c804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4FB47B24A18C633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4fb47b24a18c633(regime);
                    bencher.iter(|| native_d4fb47b24a18c633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4FB47B24A18C633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4fb47b24a18c633(regime);
                    bencher.iter(|| rust_d4fb47b24a18c633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4FB47B24A18C633.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4fb47b24a18c633(regime);
                    bencher.iter(|| reference_d4fb47b24a18c633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C3C0394BD9373CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c3c0394bd9373ca(regime);
                    bencher.iter(|| native_1c3c0394bd9373ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C3C0394BD9373CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c3c0394bd9373ca(regime);
                    bencher.iter(|| rust_1c3c0394bd9373ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C3C0394BD9373CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c3c0394bd9373ca(regime);
                    bencher.iter(|| reference_1c3c0394bd9373ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A081837671CDE843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a081837671cde843(regime);
                    bencher.iter(|| native_a081837671cde843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A081837671CDE843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a081837671cde843(regime);
                    bencher.iter(|| rust_a081837671cde843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A081837671CDE843.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a081837671cde843(regime);
                    bencher.iter(|| reference_a081837671cde843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB1E1F48BA227528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb1e1f48ba227528(regime);
                    bencher.iter(|| native_eb1e1f48ba227528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB1E1F48BA227528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb1e1f48ba227528(regime);
                    bencher.iter(|| rust_eb1e1f48ba227528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB1E1F48BA227528.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb1e1f48ba227528(regime);
                    bencher.iter(|| reference_eb1e1f48ba227528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A91F18881C7C56F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a91f18881c7c56f(regime);
                    bencher.iter(|| rust_5a91f18881c7c56f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A91F18881C7C56F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a91f18881c7c56f(regime);
                    bencher.iter(|| reference_5a91f18881c7c56f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A05B913FD41BC3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a05b913fd41bc3d(regime);
                    bencher.iter(|| native_6a05b913fd41bc3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A05B913FD41BC3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a05b913fd41bc3d(regime);
                    bencher.iter(|| rust_6a05b913fd41bc3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A05B913FD41BC3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a05b913fd41bc3d(regime);
                    bencher.iter(|| reference_6a05b913fd41bc3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B719B8F2AA4F89AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b719b8f2aa4f89aa(regime);
                    bencher.iter(|| native_b719b8f2aa4f89aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B719B8F2AA4F89AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b719b8f2aa4f89aa(regime);
                    bencher.iter(|| rust_b719b8f2aa4f89aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B719B8F2AA4F89AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b719b8f2aa4f89aa(regime);
                    bencher.iter(|| reference_b719b8f2aa4f89aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4D0DFB33E7FA338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4d0dfb33e7fa338(regime);
                    bencher.iter(|| native_c4d0dfb33e7fa338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4D0DFB33E7FA338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4d0dfb33e7fa338(regime);
                    bencher.iter(|| rust_c4d0dfb33e7fa338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4D0DFB33E7FA338.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4d0dfb33e7fa338(regime);
                    bencher.iter(|| reference_c4d0dfb33e7fa338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D51B2AE757FA09E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d51b2ae757fa09e6(regime);
                    bencher.iter(|| native_d51b2ae757fa09e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D51B2AE757FA09E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d51b2ae757fa09e6(regime);
                    bencher.iter(|| rust_d51b2ae757fa09e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D51B2AE757FA09E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d51b2ae757fa09e6(regime);
                    bencher.iter(|| reference_d51b2ae757fa09e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9FE44D53DCB856F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9fe44d53dcb856f(regime);
                    bencher.iter(|| native_d9fe44d53dcb856f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9FE44D53DCB856F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9fe44d53dcb856f(regime);
                    bencher.iter(|| rust_d9fe44d53dcb856f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9FE44D53DCB856F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9fe44d53dcb856f(regime);
                    bencher.iter(|| reference_d9fe44d53dcb856f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6FCFE18EB07722A8 , RUST_6FCFE18EB07722A8 , REFERENCE_6FCFE18EB07722A8 , NATIVE_6AE14163236561DD , RUST_6AE14163236561DD , REFERENCE_6AE14163236561DD , NATIVE_5B12CBB9E339CCD0 , RUST_5B12CBB9E339CCD0 , REFERENCE_5B12CBB9E339CCD0 , NATIVE_0B470098C8B46A1F , RUST_0B470098C8B46A1F , REFERENCE_0B470098C8B46A1F , RUST_BE8F4DD0D8164782 , REFERENCE_BE8F4DD0D8164782 , NATIVE_64AC2DD09358E0DE , RUST_64AC2DD09358E0DE , REFERENCE_64AC2DD09358E0DE , NATIVE_F4AA3276DD1F6B55 , RUST_F4AA3276DD1F6B55 , REFERENCE_F4AA3276DD1F6B55 , NATIVE_9E94FDC3CFD39A80 , RUST_9E94FDC3CFD39A80 , REFERENCE_9E94FDC3CFD39A80 , NATIVE_4DCAC44866026E74 , RUST_4DCAC44866026E74 , REFERENCE_4DCAC44866026E74 , NATIVE_E524A311E7CC182D , RUST_E524A311E7CC182D , REFERENCE_E524A311E7CC182D , NATIVE_831D02103C46EB80 , RUST_831D02103C46EB80 , REFERENCE_831D02103C46EB80 , NATIVE_3F4E61546887CB3D , RUST_3F4E61546887CB3D , REFERENCE_3F4E61546887CB3D , NATIVE_907A6FC3D6E6CC25 , RUST_907A6FC3D6E6CC25 , REFERENCE_907A6FC3D6E6CC25 , RUST_384F89D91AE798AE , REFERENCE_384F89D91AE798AE , RUST_065EBEA83E276C54 , REFERENCE_065EBEA83E276C54 , RUST_DCBB409E282999D4 , REFERENCE_DCBB409E282999D4 , NATIVE_41A95619B11A4D2B , RUST_41A95619B11A4D2B , REFERENCE_41A95619B11A4D2B , RUST_97E93145EAA085E5 , REFERENCE_97E93145EAA085E5 , RUST_D5AC13303B289825 , REFERENCE_D5AC13303B289825 , NATIVE_6A58EA0BE5E1971C , RUST_6A58EA0BE5E1971C , REFERENCE_6A58EA0BE5E1971C , NATIVE_F68FDA16E780F5A4 , RUST_F68FDA16E780F5A4 , REFERENCE_F68FDA16E780F5A4 , NATIVE_7801B502B262C804 , RUST_7801B502B262C804 , REFERENCE_7801B502B262C804 , NATIVE_D4FB47B24A18C633 , RUST_D4FB47B24A18C633 , REFERENCE_D4FB47B24A18C633 , NATIVE_1C3C0394BD9373CA , RUST_1C3C0394BD9373CA , REFERENCE_1C3C0394BD9373CA , NATIVE_A081837671CDE843 , RUST_A081837671CDE843 , REFERENCE_A081837671CDE843 , NATIVE_EB1E1F48BA227528 , RUST_EB1E1F48BA227528 , REFERENCE_EB1E1F48BA227528 , RUST_5A91F18881C7C56F , REFERENCE_5A91F18881C7C56F , NATIVE_6A05B913FD41BC3D , RUST_6A05B913FD41BC3D , REFERENCE_6A05B913FD41BC3D , NATIVE_B719B8F2AA4F89AA , RUST_B719B8F2AA4F89AA , REFERENCE_B719B8F2AA4F89AA , NATIVE_C4D0DFB33E7FA338 , RUST_C4D0DFB33E7FA338 , REFERENCE_C4D0DFB33E7FA338 , NATIVE_D51B2AE757FA09E6 , RUST_D51B2AE757FA09E6 , REFERENCE_D51B2AE757FA09E6 , NATIVE_D9FE44D53DCB856F , RUST_D9FE44D53DCB856F , REFERENCE_D9FE44D53DCB856F] , } , } ,);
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
