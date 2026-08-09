//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_ascii_anchored_000";
regexity::regex!(Native0, "([0-9]{1,3}([.-][0-9]{1,3}){3})$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([0-9]{1,3}([.-][0-9]{1,3}){3})$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(o[0-7]+(?:_[0-7]+)?)([0-9_]*)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(o[0-7]+(?:_[0-7]+)?)([0-9_]*)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\A([0-9]+)_([_a-z0-9]*)\\.?([_a-z0-9]*)?\\.rb\\z",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\A([0-9]+)_([_a-z0-9]*)\\.?([_a-z0-9]*)?\\.rb\\z",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^([A-Z]{4})([A-Z]){2}([0-9A-Z]){2}([0-9A-Z]{3})?$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^([A-Z]{4})([A-Z]){2}([0-9A-Z]){2}([0-9A-Z]{3})?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?P<lang>[a-z]{2})(?P<script>_[a-z]{4})?(?P<country>_[a-z]{2})?$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?P<lang>[a-z]{2})(?P<script>_[a-z]{4})?(?P<country>_[a-z]{2})?$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^([0-9]{4})(-[0-9]{4})? (Squiz Pty Ltd \\(ABN 77 084 670 600\\))$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^([0-9]{4})(-[0-9]{4})? (Squiz Pty Ltd \\(ABN 77 084 670 600\\))$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^([0-9]{4})-((0?[0-9])|(1[0-2]))-((0?[0-9])|([1-2][0-9])|(3[01]))( [0-9]{2}:[0-9]{2}:[0-9]{2})?$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^([0-9]{4})-((0?[0-9])|(1[0-2]))-((0?[0-9])|([1-2][0-9])|(3[01]))( [0-9]{2}:[0-9]{2}:[0-9]{2})?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^([0-9]{4})-((?:0?[0-9])|(?:1[0-2]))-((?:0?[0-9])|(?:[1-2][0-9])|(?:3[01]))( [0-9]{2}:[0-9]{2}:[0-9]{2})?$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^([0-9]{4})-((?:0?[0-9])|(?:1[0-2]))-((?:0?[0-9])|(?:[1-2][0-9])|(?:3[01]))( [0-9]{2}:[0-9]{2}:[0-9]{2})?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^[a-z]([a-zA-Z0-9_-]*[a-zA-Z0-9])*:[a-z]([a-zA-Z0-9_-]*[a-zA-Z0-9])*$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^[a-z]([a-zA-Z0-9_-]*[a-zA-Z0-9])*:[a-z]([a-zA-Z0-9_-]*[a-zA-Z0-9])*$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[1-9][0-9]*_([0-9]+_)*[0-9]+$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[1-9][0-9]*_([0-9]+_)*[0-9]+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[Yy](([/_.-]?m)([/_.-]?d([/_.-]?H)?)?)?$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[Yy](([/_.-]?m)([/_.-]?d([/_.-]?H)?)?)?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\A[a-z]([a-z0-9-]*[a-z0-9])?\\z", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\A[a-z]([a-z0-9-]*[a-z0-9])?\\z", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\A[a-z](?:[a-z0-9-]*[a-z0-9])?\\z",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\A[a-z](?:[a-z0-9-]*[a-z0-9])?\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[a-z0-9](?:[a-z0-9_-]*[a-z0-9])?$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-z0-9](?:[a-z0-9_-]*[a-z0-9])?$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[0-1]\\.[0-9]{1,2}(\\.[0-9]{1,2}){0,2}$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[0-1]\\.[0-9]{1,2}(\\.[0-9]{1,2}){0,2}$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^([a-z0-9]+([._][a-z0-9])* ?)+$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^([a-z0-9]+([._][a-z0-9])* ?)+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(>+ {0,1})+", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(>+ {0,1})+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(\\x0d?\\x0a)+", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(\\x0d?\\x0a)+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^([a-z0-9_.]+[a-z0-9_.\\- ]*[a-z0-9_.\\-]|[a-z0-9_.])+$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^([a-z0-9_.]+[a-z0-9_.\\- ]*[a-z0-9_.\\-]|[a-z0-9_.])+$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[A-Za-z]+(\\.[A-Za-z]+)+", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[A-Za-z]+(\\.[A-Za-z]+)+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\A[a-zA-Z0-9]+([._-][a-zA-Z0-9]+)*\\z",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\A[a-zA-Z0-9]+([._-][a-zA-Z0-9]+)*\\z",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\A[a-z0-9]+([\\-\\.]{1}[a-z0-9]+)*\\.[a-z]{2,}\\z",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\A[a-z0-9]+([\\-\\.]{1}[a-z0-9]+)*\\.[a-z]{2,}\\z",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[0-9]+(,[0-9]+)*$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[0-9]+(,[0-9]+)*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^[a-zA-Z0-9\\+\\/=_-]+(,[a-zA-Z0-9\\+\\/=_-]+)*$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^[a-zA-Z0-9\\+\\/=_-]+(,[a-zA-Z0-9\\+\\/=_-]+)*$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^[A-Za-z0-9_]+(\\\\[A-Za-z0-9_]+)*(::[A-Za-z0-9_]+)?$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^[A-Za-z0-9_]+(\\\\[A-Za-z0-9_]+)*(::[A-Za-z0-9_]+)?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^[0-9.]+(,[0-9.]+)?(-[0-9.]+)?:[0-9]+T[0-9]+Z$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^[0-9.]+(,[0-9.]+)?(-[0-9.]+)?:[0-9]+T[0-9]+Z$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^[a-z0-9-_\\.\\$=\\+]+@([a-z0-9-_\\.]+)+(\\.?[a-z]+)+",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^[a-z0-9-_\\.\\$=\\+]+@([a-z0-9-_\\.]+)+(\\.?[a-z]+)+",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^[a-z0-9-_=\\+]+@([a-z0-9-_\\.]+)+(\\.[a-z]{2,4})+",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^[a-z0-9-_=\\+]+@([a-z0-9-_\\.]+)+(\\.[a-z]{2,4})+",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[A-Za-z0-9_.-]++$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[A-Za-z0-9_.-]++$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[\\x20-\\x7E]*+$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[\\x20-\\x7E]*+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^([01]{8}\\.){3}[01]{8}\\z", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([01]{8}\\.){3}[01]{8}\\z", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^([0-9]{3}\\.){3}[0-9]{3}\\z", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^([0-9]{3}\\.){3}[0-9]{3}\\z", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2334usize,
        id: "9e56a61040e75453",
        pattern: "([0-9]{1,3}([.-][0-9]{1,3}){3})$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 10238usize,
        id: "daf797a7340d5001",
        pattern: "^(o[0-7]+(?:_[0-7]+)?)([0-9_]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Tokenizers/PHP.php",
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
        index: 7027usize,
        id: "35acc1c3df6f52ab",
        pattern: "\\A([0-9]+)_([_a-z0-9]*)\\.?([_a-z0-9]*)?\\.rb\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/migration.rb",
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
        index: 9704usize,
        id: "1d7e3cfb9c637c95",
        pattern: "^([A-Z]{4})([A-Z]){2}([0-9A-Z]){2}([0-9A-Z]{3})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/FinancialTool.php",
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
        index: 9483usize,
        id: "12273bfd07fa973e",
        pattern: "^(?P<lang>[a-z]{2})(?P<script>_[a-z]{4})?(?P<country>_[a-z]{2})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 9673usize,
        id: "79bf1a587111b3aa",
        pattern: "^([0-9]{4})(-[0-9]{4})? (Squiz Pty Ltd \\(ABN 77 084 670 600\\))$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Commenting/FileCommentSniff.php",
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
        index: 9674usize,
        id: "1defcf437d978e35",
        pattern: "^([0-9]{4})-((0?[0-9])|(1[0-2]))-((0?[0-9])|([1-2][0-9])|(3[01]))( [0-9]{2}:[0-9]{2}:[0-9]{2})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 9675usize,
        id: "02c2f867816666a4",
        pattern: "^([0-9]{4})-((?:0?[0-9])|(?:1[0-2]))-((?:0?[0-9])|(?:[1-2][0-9])|(?:3[01]))( [0-9]{2}:[0-9]{2}:[0-9]{2})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11614usize,
        id: "f2af4f2c3a95995b",
        pattern: "^[a-z]([a-zA-Z0-9_-]*[a-zA-Z0-9])*:[a-z]([a-zA-Z0-9_-]*[a-zA-Z0-9])*$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Template/ComponentNodeVisitor.php",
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
        index: 11132usize,
        id: "32801bd19c161e13",
        pattern: "^[1-9][0-9]*_([0-9]+_)*[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Type/Atomic/TKeyedArray.php",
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
        index: 11222usize,
        id: "3ac3a3386b89142f",
        pattern: "^[Yy](([/_.-]?m)([/_.-]?d([/_.-]?H)?)?)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/Seldaek/monolog/blob/2a50ae6f387a6da963bf2e2662803a01517a58ca/src/Monolog/Handler/RotatingFileHandler.php",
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
        index: 7165usize,
        id: "de9704eb1767e6f9",
        pattern: "\\A[a-z]([a-z0-9-]*[a-z0-9])?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 7164usize,
        id: "882d53f7f0d535ec",
        pattern: "\\A[a-z](?:[a-z0-9-]*[a-z0-9])?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/app/models/integrations/campfire.rb",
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
        index: 11455usize,
        id: "c9c0eedc4965ea92",
        pattern: "^[a-z0-9](?:[a-z0-9_-]*[a-z0-9])?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-icons-registry.php",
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
        index: 11015usize,
        id: "745a4539178a8a6a",
        pattern: "^[0-1]\\.[0-9]{1,2}(\\.[0-9]{1,2}){0,2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 9826usize,
        id: "bea498d16a6f20e9",
        pattern: "^([a-z0-9]+([._][a-z0-9])* ?)+$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/file/src/Plugin/Field/FieldType/FileItem.php",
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
        index: 8987usize,
        id: "62bffa5d961379d3",
        pattern: "^(>+ {0,1})+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_text2html.php",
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
        index: 10091usize,
        id: "3421cfdb9ccc183f",
        pattern: "^(\\x0d?\\x0a)+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/File/Fetch.pm",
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
        index: 9830usize,
        id: "ed548b38cd757f80",
        pattern: "^([a-z0-9_.]+[a-z0-9_.\\- ]*[a-z0-9_.\\-]|[a-z0-9_.])+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/AppModel.php",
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
        index: 11192usize,
        id: "6a91151890dc9655",
        pattern: "^[A-Za-z]+(\\.[A-Za-z]+)+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Search/Quicksearch.pm",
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
        index: 7145usize,
        id: "b7fbe13fa7f94a1f",
        pattern: "\\A[a-zA-Z0-9]+([._-][a-zA-Z0-9]+)*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 7141usize,
        id: "8d76e664de1d47f3",
        pattern: "\\A[a-z0-9]+([\\-\\.]{1}[a-z0-9]+)*\\.[a-z]{2,}\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/lib/middlewares/restore_original_host.rb",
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
        index: 11047usize,
        id: "38d1fa5c0006e2e6",
        pattern: "^[0-9]+(,[0-9]+)*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/settings/identity_delete.php",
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
        index: 11509usize,
        id: "d63f83b115878e5e",
        pattern: "^[a-zA-Z0-9\\+\\/=_-]+(,[a-zA-Z0-9\\+\\/=_-]+)*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/contacts/index.php",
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
        index: 11186usize,
        id: "18213a5077afb06e",
        pattern: "^[A-Za-z0-9_]+(\\\\[A-Za-z0-9_]+)*(::[A-Za-z0-9_]+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Analyzer/Statements/Expression/CallAnalyzer.php",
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
        index: 11021usize,
        id: "e4e5c06d4c8a982f",
        pattern: "^[0-9.]+(,[0-9.]+)?(-[0-9.]+)?:[0-9]+T[0-9]+Z$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/pkg.rb",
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
        index: 11445usize,
        id: "ade33630086bd341",
        pattern: "^[a-z0-9-_\\.\\$=\\+]+@([a-z0-9-_\\.]+)+(\\.?[a-z]+)+",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 11444usize,
        id: "9cbd714d9250dc19",
        pattern: "^[a-z0-9-_=\\+]+@([a-z0-9-_\\.]+)+(\\.[a-z]{2,4})+",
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
        index: 11183usize,
        id: "803e38092ea7de0b",
        pattern: "^[A-Za-z0-9_.-]++$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Security/Http/LoginLink/LoginLinkHandler.php",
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
        index: 11310usize,
        id: "7497f1d9fc0e72f7",
        pattern: "^[\\x20-\\x7E]*+$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Ansi/AnsiUtils.php",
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
        index: 9692usize,
        id: "09a936b009257e39",
        pattern: "^([01]{8}\\.){3}[01]{8}\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Ip.php",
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
        index: 9671usize,
        id: "2f28be1594fb1c2b",
        pattern: "^([0-9]{3}\\.){3}[0-9]{3}\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Ip.php",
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
    fn setup_native_9e56a61040e75453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E56A61040E75453,
        GROUP_NAME,
        "count_pcre_0_9_1_3_9e56a61040e75453"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e56a61040e75453)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e56a61040e75453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e56a61040e75453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e56a61040e75453)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e56a61040e75453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e56a61040e75453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e56a61040e75453)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e56a61040e75453)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e56a61040e75453)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e56a61040e75453)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e56a61040e75453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e56a61040e75453)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e56a61040e75453)]
    fn native_9e56a61040e75453(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e56a61040e75453"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e56a61040e75453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E56A61040E75453,
        GROUP_NAME,
        "count_rust_0_9_1_3_9e56a61040e75453"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e56a61040e75453)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e56a61040e75453)]
    fn rust_9e56a61040e75453(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e56a61040e75453"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e56a61040e75453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E56A61040E75453,
        GROUP_NAME,
        "count_rust_0_9_1_3_9e56a61040e75453"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e56a61040e75453)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e56a61040e75453)]
    fn reference_9e56a61040e75453(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e56a61040e75453"
        );
        std::hint::black_box(result)
    }
    fn setup_native_daf797a7340d5001(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAF797A7340D5001,
        GROUP_NAME,
        "count_pcre_o_0_7_0_daf797a7340d5001"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_daf797a7340d5001)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_daf797a7340d5001)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_daf797a7340d5001)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_daf797a7340d5001)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_daf797a7340d5001)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_daf797a7340d5001)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_daf797a7340d5001)]
    #[bench::zero_run(args = (7usize), setup = setup_native_daf797a7340d5001)]
    #[bench::space_run(args = (8usize), setup = setup_native_daf797a7340d5001)]
    #[bench::newline_run(args = (9usize), setup = setup_native_daf797a7340d5001)]
    #[bench::alternating(args = (10usize), setup = setup_native_daf797a7340d5001)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_daf797a7340d5001)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_daf797a7340d5001)]
    fn native_daf797a7340d5001(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_daf797a7340d5001"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_daf797a7340d5001(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAF797A7340D5001,
        GROUP_NAME,
        "count_rust_o_0_7_0_daf797a7340d5001"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::space_run(args = (8usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::alternating(args = (10usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_daf797a7340d5001)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_daf797a7340d5001)]
    fn rust_daf797a7340d5001(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_daf797a7340d5001"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_daf797a7340d5001(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAF797A7340D5001,
        GROUP_NAME,
        "count_rust_o_0_7_0_daf797a7340d5001"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_daf797a7340d5001)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_daf797a7340d5001)]
    fn reference_daf797a7340d5001(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_daf797a7340d5001"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35acc1c3df6f52ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35ACC1C3DF6F52AB,
        GROUP_NAME,
        "count_pcre_a_0_9_a_35acc1c3df6f52ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35acc1c3df6f52ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35acc1c3df6f52ab)]
    fn native_35acc1c3df6f52ab(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35acc1c3df6f52ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35acc1c3df6f52ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35ACC1C3DF6F52AB,
        GROUP_NAME,
        "count_rust_a_0_9_a_35acc1c3df6f52ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35acc1c3df6f52ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35acc1c3df6f52ab)]
    fn rust_35acc1c3df6f52ab(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35acc1c3df6f52ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35acc1c3df6f52ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35ACC1C3DF6F52AB,
        GROUP_NAME,
        "count_rust_a_0_9_a_35acc1c3df6f52ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35acc1c3df6f52ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35acc1c3df6f52ab)]
    fn reference_35acc1c3df6f52ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35acc1c3df6f52ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d7e3cfb9c637c95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D7E3CFB9C637C95,
        GROUP_NAME,
        "count_pcre_a_z_4_a_1d7e3cfb9c637c95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d7e3cfb9c637c95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d7e3cfb9c637c95)]
    fn native_1d7e3cfb9c637c95(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d7e3cfb9c637c95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d7e3cfb9c637c95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D7E3CFB9C637C95,
        GROUP_NAME,
        "count_rust_a_z_4_a_1d7e3cfb9c637c95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d7e3cfb9c637c95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d7e3cfb9c637c95)]
    fn rust_1d7e3cfb9c637c95(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d7e3cfb9c637c95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d7e3cfb9c637c95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D7E3CFB9C637C95,
        GROUP_NAME,
        "count_rust_a_z_4_a_1d7e3cfb9c637c95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d7e3cfb9c637c95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d7e3cfb9c637c95)]
    fn reference_1d7e3cfb9c637c95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d7e3cfb9c637c95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12273bfd07fa973e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12273BFD07FA973E,
        GROUP_NAME,
        "count_pcre_p_lang_a_z_12273bfd07fa973e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::space_run(args = (8usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::alternating(args = (10usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12273bfd07fa973e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12273bfd07fa973e)]
    fn native_12273bfd07fa973e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12273bfd07fa973e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12273bfd07fa973e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12273BFD07FA973E,
        GROUP_NAME,
        "count_rust_p_lang_a_z_12273bfd07fa973e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12273bfd07fa973e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12273bfd07fa973e)]
    fn rust_12273bfd07fa973e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12273bfd07fa973e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12273bfd07fa973e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12273BFD07FA973E,
        GROUP_NAME,
        "count_rust_p_lang_a_z_12273bfd07fa973e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12273bfd07fa973e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12273bfd07fa973e)]
    fn reference_12273bfd07fa973e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12273bfd07fa973e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79bf1a587111b3aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79BF1A587111B3AA,
        GROUP_NAME,
        "count_pcre_0_9_4_0_79bf1a587111b3aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79bf1a587111b3aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79bf1a587111b3aa)]
    fn native_79bf1a587111b3aa(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79bf1a587111b3aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79bf1a587111b3aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79BF1A587111B3AA,
        GROUP_NAME,
        "count_rust_0_9_4_0_79bf1a587111b3aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79bf1a587111b3aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79bf1a587111b3aa)]
    fn rust_79bf1a587111b3aa(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79bf1a587111b3aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79bf1a587111b3aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79BF1A587111B3AA,
        GROUP_NAME,
        "count_rust_0_9_4_0_79bf1a587111b3aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79bf1a587111b3aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79bf1a587111b3aa)]
    fn reference_79bf1a587111b3aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79bf1a587111b3aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1defcf437d978e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DEFCF437D978E35,
        GROUP_NAME,
        "count_pcre_0_9_4_0_1defcf437d978e35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1defcf437d978e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1defcf437d978e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1defcf437d978e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1defcf437d978e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1defcf437d978e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1defcf437d978e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1defcf437d978e35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1defcf437d978e35)]
    #[bench::space_run(args = (8usize), setup = setup_native_1defcf437d978e35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1defcf437d978e35)]
    #[bench::alternating(args = (10usize), setup = setup_native_1defcf437d978e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1defcf437d978e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1defcf437d978e35)]
    fn native_1defcf437d978e35(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1defcf437d978e35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1defcf437d978e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DEFCF437D978E35,
        GROUP_NAME,
        "count_rust_0_9_4_0_1defcf437d978e35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1defcf437d978e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1defcf437d978e35)]
    fn rust_1defcf437d978e35(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1defcf437d978e35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1defcf437d978e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DEFCF437D978E35,
        GROUP_NAME,
        "count_rust_0_9_4_0_1defcf437d978e35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1defcf437d978e35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1defcf437d978e35)]
    fn reference_1defcf437d978e35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1defcf437d978e35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02c2f867816666a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02C2F867816666A4,
        GROUP_NAME,
        "count_pcre_0_9_4_0_02c2f867816666a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02c2f867816666a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02c2f867816666a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02c2f867816666a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02c2f867816666a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02c2f867816666a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02c2f867816666a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02c2f867816666a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02c2f867816666a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_02c2f867816666a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02c2f867816666a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_02c2f867816666a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02c2f867816666a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02c2f867816666a4)]
    fn native_02c2f867816666a4(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02c2f867816666a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02c2f867816666a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02C2F867816666A4,
        GROUP_NAME,
        "count_rust_0_9_4_0_02c2f867816666a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02c2f867816666a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02c2f867816666a4)]
    fn rust_02c2f867816666a4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02c2f867816666a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02c2f867816666a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02C2F867816666A4,
        GROUP_NAME,
        "count_rust_0_9_4_0_02c2f867816666a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02c2f867816666a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02c2f867816666a4)]
    fn reference_02c2f867816666a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02c2f867816666a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2af4f2c3a95995b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2AF4F2C3A95995B,
        GROUP_NAME,
        "count_pcre_a_z_a_za_f2af4f2c3a95995b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2af4f2c3a95995b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2af4f2c3a95995b)]
    fn native_f2af4f2c3a95995b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2af4f2c3a95995b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2af4f2c3a95995b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2AF4F2C3A95995B,
        GROUP_NAME,
        "count_rust_a_z_a_za_f2af4f2c3a95995b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2af4f2c3a95995b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2af4f2c3a95995b)]
    fn rust_f2af4f2c3a95995b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2af4f2c3a95995b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2af4f2c3a95995b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2AF4F2C3A95995B,
        GROUP_NAME,
        "count_rust_a_z_a_za_f2af4f2c3a95995b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2af4f2c3a95995b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2af4f2c3a95995b)]
    fn reference_f2af4f2c3a95995b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2af4f2c3a95995b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32801bd19c161e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32801BD19C161E13,
        GROUP_NAME,
        "count_pcre_1_9_0_9_32801bd19c161e13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32801bd19c161e13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32801bd19c161e13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32801bd19c161e13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32801bd19c161e13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32801bd19c161e13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32801bd19c161e13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32801bd19c161e13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32801bd19c161e13)]
    #[bench::space_run(args = (8usize), setup = setup_native_32801bd19c161e13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32801bd19c161e13)]
    #[bench::alternating(args = (10usize), setup = setup_native_32801bd19c161e13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32801bd19c161e13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32801bd19c161e13)]
    fn native_32801bd19c161e13(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32801bd19c161e13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32801bd19c161e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32801BD19C161E13,
        GROUP_NAME,
        "count_rust_1_9_0_9_32801bd19c161e13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32801bd19c161e13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32801bd19c161e13)]
    fn rust_32801bd19c161e13(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32801bd19c161e13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32801bd19c161e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32801BD19C161E13,
        GROUP_NAME,
        "count_rust_1_9_0_9_32801bd19c161e13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32801bd19c161e13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32801bd19c161e13)]
    fn reference_32801bd19c161e13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32801bd19c161e13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ac3a3386b89142f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3AC3A3386B89142F,
        GROUP_NAME,
        "count_pcre_yy_m_d_h_3ac3a3386b89142f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ac3a3386b89142f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ac3a3386b89142f)]
    fn native_3ac3a3386b89142f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ac3a3386b89142f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ac3a3386b89142f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AC3A3386B89142F,
        GROUP_NAME,
        "count_rust_yy_m_d_h_3ac3a3386b89142f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ac3a3386b89142f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ac3a3386b89142f)]
    fn rust_3ac3a3386b89142f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ac3a3386b89142f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ac3a3386b89142f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AC3A3386B89142F,
        GROUP_NAME,
        "count_rust_yy_m_d_h_3ac3a3386b89142f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ac3a3386b89142f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ac3a3386b89142f)]
    fn reference_3ac3a3386b89142f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ac3a3386b89142f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de9704eb1767e6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE9704EB1767E6F9,
        GROUP_NAME,
        "count_pcre_a_a_z_a_de9704eb1767e6f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de9704eb1767e6f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de9704eb1767e6f9)]
    fn native_de9704eb1767e6f9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de9704eb1767e6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de9704eb1767e6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE9704EB1767E6F9,
        GROUP_NAME,
        "count_rust_a_a_z_a_de9704eb1767e6f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de9704eb1767e6f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de9704eb1767e6f9)]
    fn rust_de9704eb1767e6f9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de9704eb1767e6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de9704eb1767e6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE9704EB1767E6F9,
        GROUP_NAME,
        "count_rust_a_a_z_a_de9704eb1767e6f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de9704eb1767e6f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de9704eb1767e6f9)]
    fn reference_de9704eb1767e6f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de9704eb1767e6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_882d53f7f0d535ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_882D53F7F0D535EC,
        GROUP_NAME,
        "count_rust_a_a_z_a_882d53f7f0d535ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_882d53f7f0d535ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_882d53f7f0d535ec)]
    fn rust_882d53f7f0d535ec(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_882d53f7f0d535ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_882d53f7f0d535ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_882D53F7F0D535EC,
        GROUP_NAME,
        "count_rust_a_a_z_a_882d53f7f0d535ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_882d53f7f0d535ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_882d53f7f0d535ec)]
    fn reference_882d53f7f0d535ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_882d53f7f0d535ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9c0eedc4965ea92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9C0EEDC4965EA92,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_c9c0eedc4965ea92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9c0eedc4965ea92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9c0eedc4965ea92)]
    fn native_c9c0eedc4965ea92(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9c0eedc4965ea92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9c0eedc4965ea92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9C0EEDC4965EA92,
        GROUP_NAME,
        "count_rust_a_z0_9_a_c9c0eedc4965ea92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9c0eedc4965ea92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9c0eedc4965ea92)]
    fn rust_c9c0eedc4965ea92(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9c0eedc4965ea92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9c0eedc4965ea92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9C0EEDC4965EA92,
        GROUP_NAME,
        "count_rust_a_z0_9_a_c9c0eedc4965ea92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9c0eedc4965ea92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9c0eedc4965ea92)]
    fn reference_c9c0eedc4965ea92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9c0eedc4965ea92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_745a4539178a8a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_745A4539178A8A6A,
        GROUP_NAME,
        "count_pcre_0_1_0_9_745a4539178a8a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_745a4539178a8a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_745a4539178a8a6a)]
    fn native_745a4539178a8a6a(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_745a4539178a8a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_745a4539178a8a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_745A4539178A8A6A,
        GROUP_NAME,
        "count_rust_0_1_0_9_745a4539178a8a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_745a4539178a8a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_745a4539178a8a6a)]
    fn rust_745a4539178a8a6a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_745a4539178a8a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_745a4539178a8a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_745A4539178A8A6A,
        GROUP_NAME,
        "count_rust_0_1_0_9_745a4539178a8a6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_745a4539178a8a6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_745a4539178a8a6a)]
    fn reference_745a4539178a8a6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_745a4539178a8a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bea498d16a6f20e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEA498D16A6F20E9,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_bea498d16a6f20e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bea498d16a6f20e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bea498d16a6f20e9)]
    fn native_bea498d16a6f20e9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bea498d16a6f20e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bea498d16a6f20e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEA498D16A6F20E9,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bea498d16a6f20e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bea498d16a6f20e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bea498d16a6f20e9)]
    fn rust_bea498d16a6f20e9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bea498d16a6f20e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bea498d16a6f20e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEA498D16A6F20E9,
        GROUP_NAME,
        "count_rust_a_z0_9_a_bea498d16a6f20e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bea498d16a6f20e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bea498d16a6f20e9)]
    fn reference_bea498d16a6f20e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bea498d16a6f20e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62bffa5d961379d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_62BFFA5D961379D3, GROUP_NAME, "count_rust_0_1_62bffa5d961379d3")]
    #[bench::empty(args = (0usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62bffa5d961379d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62bffa5d961379d3)]
    fn rust_62bffa5d961379d3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62bffa5d961379d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62bffa5d961379d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62BFFA5D961379D3,
        GROUP_NAME,
        "count_rust_0_1_62bffa5d961379d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62bffa5d961379d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62bffa5d961379d3)]
    fn reference_62bffa5d961379d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62bffa5d961379d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3421cfdb9ccc183f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3421CFDB9CCC183F,
        GROUP_NAME,
        "count_rust_x0d_x0a_3421cfdb9ccc183f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3421cfdb9ccc183f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3421cfdb9ccc183f)]
    fn rust_3421cfdb9ccc183f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3421cfdb9ccc183f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3421cfdb9ccc183f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3421CFDB9CCC183F,
        GROUP_NAME,
        "count_rust_x0d_x0a_3421cfdb9ccc183f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3421cfdb9ccc183f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3421cfdb9ccc183f)]
    fn reference_3421cfdb9ccc183f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3421cfdb9ccc183f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed548b38cd757f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED548B38CD757F80,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_ed548b38cd757f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed548b38cd757f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed548b38cd757f80)]
    fn native_ed548b38cd757f80(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed548b38cd757f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed548b38cd757f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED548B38CD757F80,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ed548b38cd757f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed548b38cd757f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed548b38cd757f80)]
    fn rust_ed548b38cd757f80(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed548b38cd757f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed548b38cd757f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED548B38CD757F80,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ed548b38cd757f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed548b38cd757f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed548b38cd757f80)]
    fn reference_ed548b38cd757f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed548b38cd757f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a91151890dc9655(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A91151890DC9655,
        GROUP_NAME,
        "count_rust_a_za_z_a_6a91151890dc9655"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a91151890dc9655)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a91151890dc9655)]
    fn rust_6a91151890dc9655(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a91151890dc9655"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a91151890dc9655(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A91151890DC9655,
        GROUP_NAME,
        "count_rust_a_za_z_a_6a91151890dc9655"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a91151890dc9655)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a91151890dc9655)]
    fn reference_6a91151890dc9655(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a91151890dc9655"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7fbe13fa7f94a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7FBE13FA7F94A1F,
        GROUP_NAME,
        "count_rust_a_a_za_z0_b7fbe13fa7f94a1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7fbe13fa7f94a1f)]
    fn rust_b7fbe13fa7f94a1f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7fbe13fa7f94a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7fbe13fa7f94a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7FBE13FA7F94A1F,
        GROUP_NAME,
        "count_rust_a_a_za_z0_b7fbe13fa7f94a1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7fbe13fa7f94a1f)]
    fn reference_b7fbe13fa7f94a1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7fbe13fa7f94a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d76e664de1d47f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D76E664DE1D47F3,
        GROUP_NAME,
        "count_rust_a_a_z0_9_8d76e664de1d47f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d76e664de1d47f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d76e664de1d47f3)]
    fn rust_8d76e664de1d47f3(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d76e664de1d47f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d76e664de1d47f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D76E664DE1D47F3,
        GROUP_NAME,
        "count_rust_a_a_z0_9_8d76e664de1d47f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d76e664de1d47f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d76e664de1d47f3)]
    fn reference_8d76e664de1d47f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d76e664de1d47f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38d1fa5c0006e2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38D1FA5C0006E2E6,
        GROUP_NAME,
        "count_pcre_0_9_0_9_38d1fa5c0006e2e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38d1fa5c0006e2e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38d1fa5c0006e2e6)]
    fn native_38d1fa5c0006e2e6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38d1fa5c0006e2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38d1fa5c0006e2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38D1FA5C0006E2E6,
        GROUP_NAME,
        "count_rust_0_9_0_9_38d1fa5c0006e2e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38d1fa5c0006e2e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38d1fa5c0006e2e6)]
    fn rust_38d1fa5c0006e2e6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38d1fa5c0006e2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38d1fa5c0006e2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38D1FA5C0006E2E6,
        GROUP_NAME,
        "count_rust_0_9_0_9_38d1fa5c0006e2e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38d1fa5c0006e2e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38d1fa5c0006e2e6)]
    fn reference_38d1fa5c0006e2e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38d1fa5c0006e2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d63f83b115878e5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D63F83B115878E5E,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_d63f83b115878e5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d63f83b115878e5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d63f83b115878e5e)]
    fn native_d63f83b115878e5e(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d63f83b115878e5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d63f83b115878e5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D63F83B115878E5E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d63f83b115878e5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d63f83b115878e5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d63f83b115878e5e)]
    fn rust_d63f83b115878e5e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d63f83b115878e5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d63f83b115878e5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D63F83B115878E5E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d63f83b115878e5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d63f83b115878e5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d63f83b115878e5e)]
    fn reference_d63f83b115878e5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d63f83b115878e5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18213a5077afb06e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18213A5077AFB06E,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_18213a5077afb06e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18213a5077afb06e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18213a5077afb06e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18213a5077afb06e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18213a5077afb06e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18213a5077afb06e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18213a5077afb06e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18213a5077afb06e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18213a5077afb06e)]
    #[bench::space_run(args = (8usize), setup = setup_native_18213a5077afb06e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18213a5077afb06e)]
    #[bench::alternating(args = (10usize), setup = setup_native_18213a5077afb06e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18213a5077afb06e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18213a5077afb06e)]
    fn native_18213a5077afb06e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18213a5077afb06e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18213a5077afb06e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18213A5077AFB06E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_18213a5077afb06e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18213a5077afb06e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18213a5077afb06e)]
    fn rust_18213a5077afb06e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18213a5077afb06e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18213a5077afb06e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18213A5077AFB06E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_18213a5077afb06e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18213a5077afb06e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18213a5077afb06e)]
    fn reference_18213a5077afb06e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18213a5077afb06e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4e5c06d4c8a982f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4E5C06D4C8A982F,
        GROUP_NAME,
        "count_pcre_0_9_0_9_e4e5c06d4c8a982f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4e5c06d4c8a982f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4e5c06d4c8a982f)]
    fn native_e4e5c06d4c8a982f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4e5c06d4c8a982f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4e5c06d4c8a982f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4E5C06D4C8A982F,
        GROUP_NAME,
        "count_rust_0_9_0_9_e4e5c06d4c8a982f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4e5c06d4c8a982f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4e5c06d4c8a982f)]
    fn rust_e4e5c06d4c8a982f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4e5c06d4c8a982f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4e5c06d4c8a982f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4E5C06D4C8A982F,
        GROUP_NAME,
        "count_rust_0_9_0_9_e4e5c06d4c8a982f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4e5c06d4c8a982f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4e5c06d4c8a982f)]
    fn reference_e4e5c06d4c8a982f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4e5c06d4c8a982f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ade33630086bd341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADE33630086BD341,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ade33630086bd341"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ade33630086bd341)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ade33630086bd341)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ade33630086bd341)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ade33630086bd341)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ade33630086bd341)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ade33630086bd341)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ade33630086bd341)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ade33630086bd341)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ade33630086bd341)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ade33630086bd341)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ade33630086bd341)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ade33630086bd341)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ade33630086bd341)]
    fn rust_ade33630086bd341(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ade33630086bd341"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ade33630086bd341(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADE33630086BD341,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ade33630086bd341"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ade33630086bd341)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ade33630086bd341)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ade33630086bd341)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ade33630086bd341)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ade33630086bd341)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ade33630086bd341)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ade33630086bd341)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ade33630086bd341)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ade33630086bd341)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ade33630086bd341)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ade33630086bd341)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ade33630086bd341)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ade33630086bd341)]
    fn reference_ade33630086bd341(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ade33630086bd341"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cbd714d9250dc19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CBD714D9250DC19,
        GROUP_NAME,
        "count_rust_a_z0_9_a_9cbd714d9250dc19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cbd714d9250dc19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cbd714d9250dc19)]
    fn rust_9cbd714d9250dc19(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cbd714d9250dc19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cbd714d9250dc19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CBD714D9250DC19,
        GROUP_NAME,
        "count_rust_a_z0_9_a_9cbd714d9250dc19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cbd714d9250dc19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cbd714d9250dc19)]
    fn reference_9cbd714d9250dc19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cbd714d9250dc19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_803e38092ea7de0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_803E38092EA7DE0B,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_803e38092ea7de0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_803e38092ea7de0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_803e38092ea7de0b)]
    fn native_803e38092ea7de0b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_803e38092ea7de0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_803e38092ea7de0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_803E38092EA7DE0B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_803e38092ea7de0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_803e38092ea7de0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_803e38092ea7de0b)]
    fn rust_803e38092ea7de0b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_803e38092ea7de0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_803e38092ea7de0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_803E38092EA7DE0B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_803e38092ea7de0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_803e38092ea7de0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_803e38092ea7de0b)]
    fn reference_803e38092ea7de0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_803e38092ea7de0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7497f1d9fc0e72f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7497F1D9FC0E72F7,
        GROUP_NAME,
        "count_pcre_x20_x7e_7497f1d9fc0e72f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7497f1d9fc0e72f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7497f1d9fc0e72f7)]
    fn native_7497f1d9fc0e72f7(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7497f1d9fc0e72f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7497f1d9fc0e72f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7497F1D9FC0E72F7,
        GROUP_NAME,
        "count_rust_x20_x7e_7497f1d9fc0e72f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7497f1d9fc0e72f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7497f1d9fc0e72f7)]
    fn rust_7497f1d9fc0e72f7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7497f1d9fc0e72f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7497f1d9fc0e72f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7497F1D9FC0E72F7,
        GROUP_NAME,
        "count_rust_x20_x7e_7497f1d9fc0e72f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7497f1d9fc0e72f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7497f1d9fc0e72f7)]
    fn reference_7497f1d9fc0e72f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7497f1d9fc0e72f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09a936b009257e39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09A936B009257E39,
        GROUP_NAME,
        "count_rust_01_8_3_01_09a936b009257e39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09a936b009257e39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09a936b009257e39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09a936b009257e39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09a936b009257e39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09a936b009257e39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09a936b009257e39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09a936b009257e39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09a936b009257e39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09a936b009257e39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09a936b009257e39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09a936b009257e39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09a936b009257e39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09a936b009257e39)]
    fn rust_09a936b009257e39(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09a936b009257e39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09a936b009257e39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09A936B009257E39,
        GROUP_NAME,
        "count_rust_01_8_3_01_09a936b009257e39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09a936b009257e39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09a936b009257e39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09a936b009257e39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09a936b009257e39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09a936b009257e39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09a936b009257e39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09a936b009257e39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09a936b009257e39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09a936b009257e39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09a936b009257e39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09a936b009257e39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09a936b009257e39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09a936b009257e39)]
    fn reference_09a936b009257e39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09a936b009257e39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f28be1594fb1c2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F28BE1594FB1C2B,
        GROUP_NAME,
        "count_rust_0_9_3_3_2f28be1594fb1c2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f28be1594fb1c2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f28be1594fb1c2b)]
    fn rust_2f28be1594fb1c2b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f28be1594fb1c2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f28be1594fb1c2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F28BE1594FB1C2B,
        GROUP_NAME,
        "count_rust_0_9_3_3_2f28be1594fb1c2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f28be1594fb1c2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f28be1594fb1c2b)]
    fn reference_2f28be1594fb1c2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f28be1594fb1c2b"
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
                criterion::BenchmarkId::new(NATIVE_9E56A61040E75453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e56a61040e75453(regime);
                    bencher.iter(|| native_9e56a61040e75453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E56A61040E75453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e56a61040e75453(regime);
                    bencher.iter(|| rust_9e56a61040e75453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E56A61040E75453.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e56a61040e75453(regime);
                    bencher.iter(|| reference_9e56a61040e75453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAF797A7340D5001.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_daf797a7340d5001(regime);
                    bencher.iter(|| native_daf797a7340d5001(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAF797A7340D5001.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_daf797a7340d5001(regime);
                    bencher.iter(|| rust_daf797a7340d5001(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAF797A7340D5001.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_daf797a7340d5001(regime);
                    bencher.iter(|| reference_daf797a7340d5001(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35ACC1C3DF6F52AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35acc1c3df6f52ab(regime);
                    bencher.iter(|| native_35acc1c3df6f52ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35ACC1C3DF6F52AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35acc1c3df6f52ab(regime);
                    bencher.iter(|| rust_35acc1c3df6f52ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35ACC1C3DF6F52AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35acc1c3df6f52ab(regime);
                    bencher.iter(|| reference_35acc1c3df6f52ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D7E3CFB9C637C95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d7e3cfb9c637c95(regime);
                    bencher.iter(|| native_1d7e3cfb9c637c95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D7E3CFB9C637C95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d7e3cfb9c637c95(regime);
                    bencher.iter(|| rust_1d7e3cfb9c637c95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D7E3CFB9C637C95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d7e3cfb9c637c95(regime);
                    bencher.iter(|| reference_1d7e3cfb9c637c95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12273BFD07FA973E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12273bfd07fa973e(regime);
                    bencher.iter(|| native_12273bfd07fa973e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12273BFD07FA973E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12273bfd07fa973e(regime);
                    bencher.iter(|| rust_12273bfd07fa973e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12273BFD07FA973E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12273bfd07fa973e(regime);
                    bencher.iter(|| reference_12273bfd07fa973e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79BF1A587111B3AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79bf1a587111b3aa(regime);
                    bencher.iter(|| native_79bf1a587111b3aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79BF1A587111B3AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79bf1a587111b3aa(regime);
                    bencher.iter(|| rust_79bf1a587111b3aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79BF1A587111B3AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79bf1a587111b3aa(regime);
                    bencher.iter(|| reference_79bf1a587111b3aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DEFCF437D978E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1defcf437d978e35(regime);
                    bencher.iter(|| native_1defcf437d978e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DEFCF437D978E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1defcf437d978e35(regime);
                    bencher.iter(|| rust_1defcf437d978e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DEFCF437D978E35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1defcf437d978e35(regime);
                    bencher.iter(|| reference_1defcf437d978e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02C2F867816666A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02c2f867816666a4(regime);
                    bencher.iter(|| native_02c2f867816666a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02C2F867816666A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02c2f867816666a4(regime);
                    bencher.iter(|| rust_02c2f867816666a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02C2F867816666A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02c2f867816666a4(regime);
                    bencher.iter(|| reference_02c2f867816666a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2AF4F2C3A95995B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2af4f2c3a95995b(regime);
                    bencher.iter(|| native_f2af4f2c3a95995b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2AF4F2C3A95995B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2af4f2c3a95995b(regime);
                    bencher.iter(|| rust_f2af4f2c3a95995b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2AF4F2C3A95995B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2af4f2c3a95995b(regime);
                    bencher.iter(|| reference_f2af4f2c3a95995b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32801BD19C161E13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32801bd19c161e13(regime);
                    bencher.iter(|| native_32801bd19c161e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32801BD19C161E13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32801bd19c161e13(regime);
                    bencher.iter(|| rust_32801bd19c161e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32801BD19C161E13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32801bd19c161e13(regime);
                    bencher.iter(|| reference_32801bd19c161e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3AC3A3386B89142F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ac3a3386b89142f(regime);
                    bencher.iter(|| native_3ac3a3386b89142f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AC3A3386B89142F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ac3a3386b89142f(regime);
                    bencher.iter(|| rust_3ac3a3386b89142f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AC3A3386B89142F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ac3a3386b89142f(regime);
                    bencher.iter(|| reference_3ac3a3386b89142f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE9704EB1767E6F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de9704eb1767e6f9(regime);
                    bencher.iter(|| native_de9704eb1767e6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE9704EB1767E6F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de9704eb1767e6f9(regime);
                    bencher.iter(|| rust_de9704eb1767e6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE9704EB1767E6F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de9704eb1767e6f9(regime);
                    bencher.iter(|| reference_de9704eb1767e6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_882D53F7F0D535EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_882d53f7f0d535ec(regime);
                    bencher.iter(|| rust_882d53f7f0d535ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_882D53F7F0D535EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_882d53f7f0d535ec(regime);
                    bencher.iter(|| reference_882d53f7f0d535ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9C0EEDC4965EA92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9c0eedc4965ea92(regime);
                    bencher.iter(|| native_c9c0eedc4965ea92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9C0EEDC4965EA92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9c0eedc4965ea92(regime);
                    bencher.iter(|| rust_c9c0eedc4965ea92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9C0EEDC4965EA92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9c0eedc4965ea92(regime);
                    bencher.iter(|| reference_c9c0eedc4965ea92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_745A4539178A8A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_745a4539178a8a6a(regime);
                    bencher.iter(|| native_745a4539178a8a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_745A4539178A8A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_745a4539178a8a6a(regime);
                    bencher.iter(|| rust_745a4539178a8a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_745A4539178A8A6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_745a4539178a8a6a(regime);
                    bencher.iter(|| reference_745a4539178a8a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEA498D16A6F20E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bea498d16a6f20e9(regime);
                    bencher.iter(|| native_bea498d16a6f20e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEA498D16A6F20E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bea498d16a6f20e9(regime);
                    bencher.iter(|| rust_bea498d16a6f20e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEA498D16A6F20E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bea498d16a6f20e9(regime);
                    bencher.iter(|| reference_bea498d16a6f20e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62BFFA5D961379D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62bffa5d961379d3(regime);
                    bencher.iter(|| rust_62bffa5d961379d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62BFFA5D961379D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62bffa5d961379d3(regime);
                    bencher.iter(|| reference_62bffa5d961379d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3421CFDB9CCC183F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3421cfdb9ccc183f(regime);
                    bencher.iter(|| rust_3421cfdb9ccc183f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3421CFDB9CCC183F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3421cfdb9ccc183f(regime);
                    bencher.iter(|| reference_3421cfdb9ccc183f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED548B38CD757F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed548b38cd757f80(regime);
                    bencher.iter(|| native_ed548b38cd757f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED548B38CD757F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed548b38cd757f80(regime);
                    bencher.iter(|| rust_ed548b38cd757f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED548B38CD757F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed548b38cd757f80(regime);
                    bencher.iter(|| reference_ed548b38cd757f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A91151890DC9655.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a91151890dc9655(regime);
                    bencher.iter(|| rust_6a91151890dc9655(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A91151890DC9655.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a91151890dc9655(regime);
                    bencher.iter(|| reference_6a91151890dc9655(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7FBE13FA7F94A1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7fbe13fa7f94a1f(regime);
                    bencher.iter(|| rust_b7fbe13fa7f94a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7FBE13FA7F94A1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7fbe13fa7f94a1f(regime);
                    bencher.iter(|| reference_b7fbe13fa7f94a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D76E664DE1D47F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d76e664de1d47f3(regime);
                    bencher.iter(|| rust_8d76e664de1d47f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D76E664DE1D47F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d76e664de1d47f3(regime);
                    bencher.iter(|| reference_8d76e664de1d47f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38D1FA5C0006E2E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38d1fa5c0006e2e6(regime);
                    bencher.iter(|| native_38d1fa5c0006e2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38D1FA5C0006E2E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38d1fa5c0006e2e6(regime);
                    bencher.iter(|| rust_38d1fa5c0006e2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38D1FA5C0006E2E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38d1fa5c0006e2e6(regime);
                    bencher.iter(|| reference_38d1fa5c0006e2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D63F83B115878E5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d63f83b115878e5e(regime);
                    bencher.iter(|| native_d63f83b115878e5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D63F83B115878E5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d63f83b115878e5e(regime);
                    bencher.iter(|| rust_d63f83b115878e5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D63F83B115878E5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d63f83b115878e5e(regime);
                    bencher.iter(|| reference_d63f83b115878e5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18213A5077AFB06E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18213a5077afb06e(regime);
                    bencher.iter(|| native_18213a5077afb06e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18213A5077AFB06E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18213a5077afb06e(regime);
                    bencher.iter(|| rust_18213a5077afb06e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18213A5077AFB06E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18213a5077afb06e(regime);
                    bencher.iter(|| reference_18213a5077afb06e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4E5C06D4C8A982F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4e5c06d4c8a982f(regime);
                    bencher.iter(|| native_e4e5c06d4c8a982f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4E5C06D4C8A982F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4e5c06d4c8a982f(regime);
                    bencher.iter(|| rust_e4e5c06d4c8a982f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4E5C06D4C8A982F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4e5c06d4c8a982f(regime);
                    bencher.iter(|| reference_e4e5c06d4c8a982f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADE33630086BD341.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ade33630086bd341(regime);
                    bencher.iter(|| rust_ade33630086bd341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADE33630086BD341.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ade33630086bd341(regime);
                    bencher.iter(|| reference_ade33630086bd341(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CBD714D9250DC19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cbd714d9250dc19(regime);
                    bencher.iter(|| rust_9cbd714d9250dc19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CBD714D9250DC19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cbd714d9250dc19(regime);
                    bencher.iter(|| reference_9cbd714d9250dc19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_803E38092EA7DE0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_803e38092ea7de0b(regime);
                    bencher.iter(|| native_803e38092ea7de0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_803E38092EA7DE0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_803e38092ea7de0b(regime);
                    bencher.iter(|| rust_803e38092ea7de0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_803E38092EA7DE0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_803e38092ea7de0b(regime);
                    bencher.iter(|| reference_803e38092ea7de0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7497F1D9FC0E72F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7497f1d9fc0e72f7(regime);
                    bencher.iter(|| native_7497f1d9fc0e72f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7497F1D9FC0E72F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7497f1d9fc0e72f7(regime);
                    bencher.iter(|| rust_7497f1d9fc0e72f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7497F1D9FC0E72F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7497f1d9fc0e72f7(regime);
                    bencher.iter(|| reference_7497f1d9fc0e72f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09A936B009257E39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09a936b009257e39(regime);
                    bencher.iter(|| rust_09a936b009257e39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09A936B009257E39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09a936b009257e39(regime);
                    bencher.iter(|| reference_09a936b009257e39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F28BE1594FB1C2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f28be1594fb1c2b(regime);
                    bencher.iter(|| rust_2f28be1594fb1c2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F28BE1594FB1C2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f28be1594fb1c2b(regime);
                    bencher.iter(|| reference_2f28be1594fb1c2b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9E56A61040E75453 , RUST_9E56A61040E75453 , REFERENCE_9E56A61040E75453 , NATIVE_DAF797A7340D5001 , RUST_DAF797A7340D5001 , REFERENCE_DAF797A7340D5001 , NATIVE_35ACC1C3DF6F52AB , RUST_35ACC1C3DF6F52AB , REFERENCE_35ACC1C3DF6F52AB , NATIVE_1D7E3CFB9C637C95 , RUST_1D7E3CFB9C637C95 , REFERENCE_1D7E3CFB9C637C95 , NATIVE_12273BFD07FA973E , RUST_12273BFD07FA973E , REFERENCE_12273BFD07FA973E , NATIVE_79BF1A587111B3AA , RUST_79BF1A587111B3AA , REFERENCE_79BF1A587111B3AA , NATIVE_1DEFCF437D978E35 , RUST_1DEFCF437D978E35 , REFERENCE_1DEFCF437D978E35 , NATIVE_02C2F867816666A4 , RUST_02C2F867816666A4 , REFERENCE_02C2F867816666A4 , NATIVE_F2AF4F2C3A95995B , RUST_F2AF4F2C3A95995B , REFERENCE_F2AF4F2C3A95995B , NATIVE_32801BD19C161E13 , RUST_32801BD19C161E13 , REFERENCE_32801BD19C161E13 , NATIVE_3AC3A3386B89142F , RUST_3AC3A3386B89142F , REFERENCE_3AC3A3386B89142F , NATIVE_DE9704EB1767E6F9 , RUST_DE9704EB1767E6F9 , REFERENCE_DE9704EB1767E6F9 , RUST_882D53F7F0D535EC , REFERENCE_882D53F7F0D535EC , NATIVE_C9C0EEDC4965EA92 , RUST_C9C0EEDC4965EA92 , REFERENCE_C9C0EEDC4965EA92 , NATIVE_745A4539178A8A6A , RUST_745A4539178A8A6A , REFERENCE_745A4539178A8A6A , NATIVE_BEA498D16A6F20E9 , RUST_BEA498D16A6F20E9 , REFERENCE_BEA498D16A6F20E9 , RUST_62BFFA5D961379D3 , REFERENCE_62BFFA5D961379D3 , RUST_3421CFDB9CCC183F , REFERENCE_3421CFDB9CCC183F , NATIVE_ED548B38CD757F80 , RUST_ED548B38CD757F80 , REFERENCE_ED548B38CD757F80 , RUST_6A91151890DC9655 , REFERENCE_6A91151890DC9655 , RUST_B7FBE13FA7F94A1F , REFERENCE_B7FBE13FA7F94A1F , RUST_8D76E664DE1D47F3 , REFERENCE_8D76E664DE1D47F3 , NATIVE_38D1FA5C0006E2E6 , RUST_38D1FA5C0006E2E6 , REFERENCE_38D1FA5C0006E2E6 , NATIVE_D63F83B115878E5E , RUST_D63F83B115878E5E , REFERENCE_D63F83B115878E5E , NATIVE_18213A5077AFB06E , RUST_18213A5077AFB06E , REFERENCE_18213A5077AFB06E , NATIVE_E4E5C06D4C8A982F , RUST_E4E5C06D4C8A982F , REFERENCE_E4E5C06D4C8A982F , RUST_ADE33630086BD341 , REFERENCE_ADE33630086BD341 , RUST_9CBD714D9250DC19 , REFERENCE_9CBD714D9250DC19 , NATIVE_803E38092EA7DE0B , RUST_803E38092EA7DE0B , REFERENCE_803E38092EA7DE0B , NATIVE_7497F1D9FC0E72F7 , RUST_7497F1D9FC0E72F7 , REFERENCE_7497F1D9FC0E72F7 , RUST_09A936B009257E39 , REFERENCE_09A936B009257E39 , RUST_2F28BE1594FB1C2B , REFERENCE_2F28BE1594FB1C2B] , } , } ,);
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
