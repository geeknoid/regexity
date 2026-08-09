//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_000";
regexity::regex!(Native0, "(^\\s*\\* version:)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(^\\s*\\* version:)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^\\s*\\* module:)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^\\s*\\* module:)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(^\\s*\\* date:)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(^\\s*\\* date:)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(^\\s*\\/\\/.*)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(^\\s*\\/\\/.*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(^\\SELECT (DISTINCT)?)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(^\\SELECT (DISTINCT)?)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?m)(?P<beginsp>^\\s+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?m)(?P<beginsp>^\\s+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?m)(?P<endsp>\\s+$)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?m)(?P<endsp>\\s+$)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(\\[img\\b[^\\]]*\\]\\s*([^\\[\\]\\s]+)\\s*\\[/img\\])",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(\\[img\\b[^\\]]*\\]\\s*([^\\[\\]\\s]+)\\s*\\[/img\\])",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(^[^\\?]+)\\?.+", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(^[^\\?]+)\\?.+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(^\\@[^\\/]+\\/)\\.\\.\\/(.*)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(^\\@[^\\/]+\\/)\\.\\.\\/(.*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(\\s*<MAILER-DAEMON>)$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(\\s*<MAILER-DAEMON>)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(\\b)url\\s*\\(\\s*['\"]?([^'\"\\)]*)['\"]?\\s*\\)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(\\b)url\\s*\\(\\s*['\"]?([^'\"\\)]*)['\"]?\\s*\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "([\\$*])([\\w\\:\\']*)\\bVERSION\\b.*?\\=(.*)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "([\\$*])([\\w\\:\\']*)\\bVERSION\\b.*?\\=(.*)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "([^\\\\]+?)(type)?$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "([^\\\\]+?)(type)?$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(\\d{1,3})(\\d{3})(\\d{4}$)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(\\d{1,3})(\\d{3})(\\d{4}$)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "([^.]{2,63})$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "([^.]{2,63})$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(.*)[[:blank:]](.*)[[:blank:]](.*)$",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(.*)[[:blank:]](.*)[[:blank:]](.*)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(.*):(\\d+):?.*$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(.*):(\\d+):?.*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(.*)@(\\d+)x\\.(.*)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(.*)@(\\d+)x\\.(.*)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(\\d{0,3})(\\d{3})(\\d{4})$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(\\d{0,3})(\\d{3})(\\d{4})$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "([^.])\\.+(\\s*)\\z", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "([^.])\\.+(\\s*)\\z", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(([^']*)'[^']*')", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(([^']*)'[^']*')", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^([a-z]:)[\\\\]+(.+)$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^([a-z]:)[\\\\]+(.+)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(\\S+\\s+\\S+\\s+\\d{1,2}\\s+\\d{1,2}:\\d{1,2}:\\d{1,2}\\s+\\d+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(\\S+\\s+\\S+\\s+\\d{1,2}\\s+\\d{1,2}:\\d{1,2}:\\d{1,2}\\s+\\d+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(.+\\.)\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(.+\\.)\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(\\w+-HTTPClient)\\/(\\d+)\\.(\\d+)-(\\S+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(\\w+-HTTPClient)\\/(\\d+)\\.(\\d+)-(\\S+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(\\d+\\.\\d+\\.)(\\d+)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(\\d+\\.\\d+\\.)(\\d+)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(\\d+\\.x-\\d+\\.).*$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(\\d+\\.x-\\d+\\.).*$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(\\d+\\.\\d+\\.\\d+\\.\\d+) (\\S+) (\\S+) ",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(\\d+\\.\\d+\\.\\d+\\.\\d+) (\\S+) (\\S+) ",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^([\\w-]+\\.[\\w][\\w\\s-]*[\\w])(.*)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^([\\w-]+\\.[\\w][\\w\\s-]*[\\w])(.*)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^([-\\d]{10}\\s[:\\d]{8})\\sstatus\\s(\\S+)\\s(\\S+)\\s(\\S+)$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^([-\\d]{10}\\s[:\\d]{8})\\sstatus\\s(\\S+)\\s(\\S+)\\s(\\S+)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(\\d{9,10}\\.\\d{3})(\\s+)(\\d+)\\s(\\S+)\\s(\\w+)\\/(\\d{3})",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(\\d{9,10}\\.\\d{3})(\\s+)(\\d+)\\s(\\S+)\\s(\\w+)\\/(\\d{3})",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2916usize,
        id: "4c41449d29ec27fb",
        pattern: "(^\\s*\\* version:)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 2915usize,
        id: "649512b93d1a50a3",
        pattern: "(^\\s*\\* module:)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 2914usize,
        id: "8e36bfb8aa2face3",
        pattern: "(^\\s*\\* date:)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 2917usize,
        id: "e1f2ba4aa787f4cb",
        pattern: "(^\\s*\\/\\/.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 2910usize,
        id: "996b958be9396368",
        pattern: "(^\\SELECT (DISTINCT)?)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/pdo/subdrivers/pdo_sqlsrv_driver.php",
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
        index: 1644usize,
        id: "d4fa7d6ecb00f1fe",
        pattern: "(?m)(?P<beginsp>^\\s+)",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-table/src/util.rs#L148",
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
        index: 1645usize,
        id: "5089c8511ecaf14c",
        pattern: "(?m)(?P<endsp>\\s+$)",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-table/src/util.rs#L151",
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
        index: 2691usize,
        id: "8555c6c0549b176d",
        pattern: "(\\[img\\b[^\\]]*\\]\\s*([^\\[\\]\\s]+)\\s*\\[/img\\])",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 2903usize,
        id: "37ebcd60b479a0d8",
        pattern: "(^[^\\?]+)\\?.+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Template.pm",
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
        index: 2909usize,
        id: "58371f0c5156820f",
        pattern: "(^\\@[^\\/]+\\/)\\.\\.\\/(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Template/Loader/FilesystemLoader.php",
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
        index: 2831usize,
        id: "2cdf94bdf01b74fa",
        pattern: "(\\s*<MAILER-DAEMON>)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime.php",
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
        index: 2708usize,
        id: "1450d2567007d410",
        pattern: "(\\b)url\\s*\\(\\s*['\"]?([^'\"\\)]*)['\"]?\\s*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 2393usize,
        id: "69ba42c502b8372a",
        pattern: "([\\$*])([\\w\\:\\']*)\\bVERSION\\b.*?\\=(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 2516usize,
        id: "8c8b3f50adb7ac02",
        pattern: "([^\\\\]+?)(type)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Form/Util/StringUtil.php",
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
        index: 2782usize,
        id: "630b308ec3b9324d",
        pattern: "(\\d{1,3})(\\d{3})(\\d{4}$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/number_helper/number_to_phone_converter.rb",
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
        index: 2477usize,
        id: "3609ad6cb9d7e805",
        pattern: "([^.]{2,63})$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Hostname.php",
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
        index: 655usize,
        id: "8b6bed1e0dce33c0",
        pattern: "(.*)[[:blank:]](.*)[[:blank:]](.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/package/paludis.rb",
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
        index: 650usize,
        id: "ee85e4efec96a78d",
        pattern: "(.*):(\\d+):?.*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/resource.rb",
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
        index: 654usize,
        id: "80437783e8d3c25d",
        pattern: "(.*)@(\\d+)x\\.(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Page/Medium/AbstractMedia.php",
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
        index: 2775usize,
        id: "a4b8705edba94db6",
        pattern: "(\\d{0,3})(\\d{3})(\\d{4})$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/number_helper/number_to_phone_converter.rb",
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
        index: 2476usize,
        id: "a5974776c83bc1f9",
        pattern: "([^.])\\.+(\\s*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/text_cleaner.rb",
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
        index: 8803usize,
        id: "9f959822ffd4b2bf",
        pattern: "^(([^']*)'[^']*')",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime_decode.php",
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
        index: 9866usize,
        id: "2d150c474315ac6f",
        pattern: "^([a-z]:)[\\\\]+(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Command/ServerCommand.php",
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
        index: 9930usize,
        id: "c3a7d17b5778d267",
        pattern: "^(\\S+\\s+\\S+\\s+\\d{1,2}\\s+\\d{1,2}:\\d{1,2}:\\d{1,2}\\s+\\d+)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_vsftpd.c",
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
        index: 8956usize,
        id: "b5dcd4340c8c2425",
        pattern: "^(.+\\.)\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Cookie.php",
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
        index: 10085usize,
        id: "a041e62cf246f133",
        pattern: "^(\\w+-HTTPClient)\\/(\\d+)\\.(\\d+)-(\\S+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9991usize,
        id: "1edf4bdba967f188",
        pattern: "^(\\d+\\.\\d+\\.)(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Version.php",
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
        index: 9994usize,
        id: "4c8a0190270ac70d",
        pattern: "^(\\d+\\.x-\\d+\\.).*$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/locale/src/LocaleProjectRepository.php",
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
        index: 9992usize,
        id: "a9918ec059beeed8",
        pattern: "^(\\d+\\.\\d+\\.\\d+\\.\\d+) (\\S+) (\\S+) ",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_proftpd.c",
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
        index: 9743usize,
        id: "2cfb3c2a15c69303",
        pattern: "^([\\w-]+\\.[\\w][\\w\\s-]*[\\w])(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/IdentifierQuoter.php",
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
        index: 9639usize,
        id: "e0e94b9e693a5360",
        pattern: "^([-\\d]{10}\\s[:\\d]{8})\\sstatus\\s(\\S+)\\s(\\S+)\\s(\\S+)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_dpkg.c",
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
        index: 10020usize,
        id: "975ffcc1579bc049",
        pattern: "^(\\d{9,10}\\.\\d{3})(\\s+)(\\d+)\\s(\\S+)\\s(\\w+)\\/(\\d{3})",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_squid.c",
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
    fn setup_native_4c41449d29ec27fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C41449D29EC27FB,
        GROUP_NAME,
        "count_pcre_s_version_4c41449d29ec27fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c41449d29ec27fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c41449d29ec27fb)]
    fn native_4c41449d29ec27fb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c41449d29ec27fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c41449d29ec27fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C41449D29EC27FB,
        GROUP_NAME,
        "count_rust_s_version_4c41449d29ec27fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c41449d29ec27fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c41449d29ec27fb)]
    fn rust_4c41449d29ec27fb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c41449d29ec27fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c41449d29ec27fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C41449D29EC27FB,
        GROUP_NAME,
        "count_rust_s_version_4c41449d29ec27fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c41449d29ec27fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c41449d29ec27fb)]
    fn reference_4c41449d29ec27fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c41449d29ec27fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_649512b93d1a50a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_649512B93D1A50A3,
        GROUP_NAME,
        "count_pcre_s_module_649512b93d1a50a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_649512b93d1a50a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_649512b93d1a50a3)]
    fn native_649512b93d1a50a3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_649512b93d1a50a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_649512b93d1a50a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_649512B93D1A50A3,
        GROUP_NAME,
        "count_rust_s_module_649512b93d1a50a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_649512b93d1a50a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_649512b93d1a50a3)]
    fn rust_649512b93d1a50a3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_649512b93d1a50a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_649512b93d1a50a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_649512B93D1A50A3,
        GROUP_NAME,
        "count_rust_s_module_649512b93d1a50a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_649512b93d1a50a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_649512b93d1a50a3)]
    fn reference_649512b93d1a50a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_649512b93d1a50a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e36bfb8aa2face3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E36BFB8AA2FACE3,
        GROUP_NAME,
        "count_pcre_s_date_8e36bfb8aa2face3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e36bfb8aa2face3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e36bfb8aa2face3)]
    fn native_8e36bfb8aa2face3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e36bfb8aa2face3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e36bfb8aa2face3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E36BFB8AA2FACE3,
        GROUP_NAME,
        "count_rust_s_date_8e36bfb8aa2face3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e36bfb8aa2face3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e36bfb8aa2face3)]
    fn rust_8e36bfb8aa2face3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e36bfb8aa2face3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e36bfb8aa2face3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E36BFB8AA2FACE3,
        GROUP_NAME,
        "count_rust_s_date_8e36bfb8aa2face3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e36bfb8aa2face3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e36bfb8aa2face3)]
    fn reference_8e36bfb8aa2face3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e36bfb8aa2face3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1f2ba4aa787f4cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E1F2BA4AA787F4CB, GROUP_NAME, "count_pcre_s_e1f2ba4aa787f4cb")]
    #[bench::empty(args = (0usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1f2ba4aa787f4cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1f2ba4aa787f4cb)]
    fn native_e1f2ba4aa787f4cb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1f2ba4aa787f4cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1f2ba4aa787f4cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E1F2BA4AA787F4CB, GROUP_NAME, "count_rust_s_e1f2ba4aa787f4cb")]
    #[bench::empty(args = (0usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1f2ba4aa787f4cb)]
    fn rust_e1f2ba4aa787f4cb(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1f2ba4aa787f4cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1f2ba4aa787f4cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1F2BA4AA787F4CB,
        GROUP_NAME,
        "count_rust_s_e1f2ba4aa787f4cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1f2ba4aa787f4cb)]
    fn reference_e1f2ba4aa787f4cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1f2ba4aa787f4cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_996b958be9396368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_996B958BE9396368,
        GROUP_NAME,
        "count_pcre_select_distinct_996b958be9396368"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_996b958be9396368)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_996b958be9396368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_996b958be9396368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_996b958be9396368)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_996b958be9396368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_996b958be9396368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_996b958be9396368)]
    #[bench::zero_run(args = (7usize), setup = setup_native_996b958be9396368)]
    #[bench::space_run(args = (8usize), setup = setup_native_996b958be9396368)]
    #[bench::newline_run(args = (9usize), setup = setup_native_996b958be9396368)]
    #[bench::alternating(args = (10usize), setup = setup_native_996b958be9396368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_996b958be9396368)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_996b958be9396368)]
    fn native_996b958be9396368(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_996b958be9396368"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_996b958be9396368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_996B958BE9396368,
        GROUP_NAME,
        "count_rust_select_distinct_996b958be9396368"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_996b958be9396368)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_996b958be9396368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_996b958be9396368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_996b958be9396368)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_996b958be9396368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_996b958be9396368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_996b958be9396368)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_996b958be9396368)]
    #[bench::space_run(args = (8usize), setup = setup_rust_996b958be9396368)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_996b958be9396368)]
    #[bench::alternating(args = (10usize), setup = setup_rust_996b958be9396368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_996b958be9396368)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_996b958be9396368)]
    fn rust_996b958be9396368(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_996b958be9396368"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_996b958be9396368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_996B958BE9396368,
        GROUP_NAME,
        "count_rust_select_distinct_996b958be9396368"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_996b958be9396368)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_996b958be9396368)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_996b958be9396368)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_996b958be9396368)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_996b958be9396368)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_996b958be9396368)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_996b958be9396368)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_996b958be9396368)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_996b958be9396368)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_996b958be9396368)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_996b958be9396368)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_996b958be9396368)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_996b958be9396368)]
    fn reference_996b958be9396368(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_996b958be9396368"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4fa7d6ecb00f1fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4FA7D6ECB00F1FE,
        GROUP_NAME,
        "count_pcre_m_p_beginsp_s_d4fa7d6ecb00f1fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4fa7d6ecb00f1fe)]
    fn native_d4fa7d6ecb00f1fe(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4fa7d6ecb00f1fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4fa7d6ecb00f1fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4FA7D6ECB00F1FE,
        GROUP_NAME,
        "count_rust_m_p_beginsp_s_d4fa7d6ecb00f1fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4fa7d6ecb00f1fe)]
    fn rust_d4fa7d6ecb00f1fe(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4fa7d6ecb00f1fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4fa7d6ecb00f1fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4FA7D6ECB00F1FE,
        GROUP_NAME,
        "count_rust_m_p_beginsp_s_d4fa7d6ecb00f1fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4fa7d6ecb00f1fe)]
    fn reference_d4fa7d6ecb00f1fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4fa7d6ecb00f1fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5089c8511ecaf14c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5089C8511ECAF14C,
        GROUP_NAME,
        "count_pcre_m_p_endsp_s_5089c8511ecaf14c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5089c8511ecaf14c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5089c8511ecaf14c)]
    fn native_5089c8511ecaf14c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5089c8511ecaf14c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5089c8511ecaf14c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5089C8511ECAF14C,
        GROUP_NAME,
        "count_rust_m_p_endsp_s_5089c8511ecaf14c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5089c8511ecaf14c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5089c8511ecaf14c)]
    fn rust_5089c8511ecaf14c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5089c8511ecaf14c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5089c8511ecaf14c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5089C8511ECAF14C,
        GROUP_NAME,
        "count_rust_m_p_endsp_s_5089c8511ecaf14c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5089c8511ecaf14c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5089c8511ecaf14c)]
    fn reference_5089c8511ecaf14c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5089c8511ecaf14c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8555c6c0549b176d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8555C6C0549B176D,
        GROUP_NAME,
        "count_rust_img_b_s_s_8555c6c0549b176d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8555c6c0549b176d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8555c6c0549b176d)]
    fn rust_8555c6c0549b176d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8555c6c0549b176d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8555c6c0549b176d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8555C6C0549B176D,
        GROUP_NAME,
        "count_rust_img_b_s_s_8555c6c0549b176d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8555c6c0549b176d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8555c6c0549b176d)]
    fn reference_8555c6c0549b176d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8555c6c0549b176d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37ebcd60b479a0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37EBCD60B479A0D8,
        GROUP_NAME,
        "count_pcre_pattern_37ebcd60b479a0d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37ebcd60b479a0d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37ebcd60b479a0d8)]
    fn native_37ebcd60b479a0d8(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37ebcd60b479a0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37ebcd60b479a0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37EBCD60B479A0D8,
        GROUP_NAME,
        "count_rust_pattern_37ebcd60b479a0d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37ebcd60b479a0d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37ebcd60b479a0d8)]
    fn rust_37ebcd60b479a0d8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37ebcd60b479a0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37ebcd60b479a0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37EBCD60B479A0D8,
        GROUP_NAME,
        "count_rust_pattern_37ebcd60b479a0d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37ebcd60b479a0d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37ebcd60b479a0d8)]
    fn reference_37ebcd60b479a0d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37ebcd60b479a0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58371f0c5156820f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58371F0C5156820F,
        GROUP_NAME,
        "count_pcre_pattern_58371f0c5156820f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58371f0c5156820f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58371f0c5156820f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58371f0c5156820f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58371f0c5156820f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58371f0c5156820f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58371f0c5156820f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58371f0c5156820f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58371f0c5156820f)]
    #[bench::space_run(args = (8usize), setup = setup_native_58371f0c5156820f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58371f0c5156820f)]
    #[bench::alternating(args = (10usize), setup = setup_native_58371f0c5156820f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58371f0c5156820f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58371f0c5156820f)]
    fn native_58371f0c5156820f(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58371f0c5156820f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58371f0c5156820f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58371F0C5156820F,
        GROUP_NAME,
        "count_rust_pattern_58371f0c5156820f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58371f0c5156820f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58371f0c5156820f)]
    fn rust_58371f0c5156820f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58371f0c5156820f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58371f0c5156820f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58371F0C5156820F,
        GROUP_NAME,
        "count_rust_pattern_58371f0c5156820f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58371f0c5156820f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58371f0c5156820f)]
    fn reference_58371f0c5156820f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58371f0c5156820f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cdf94bdf01b74fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CDF94BDF01B74FA,
        GROUP_NAME,
        "count_pcre_s_mailer_daemon_2cdf94bdf01b74fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cdf94bdf01b74fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cdf94bdf01b74fa)]
    fn native_2cdf94bdf01b74fa(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cdf94bdf01b74fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cdf94bdf01b74fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CDF94BDF01B74FA,
        GROUP_NAME,
        "count_rust_s_mailer_daemon_2cdf94bdf01b74fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cdf94bdf01b74fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cdf94bdf01b74fa)]
    fn rust_2cdf94bdf01b74fa(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cdf94bdf01b74fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cdf94bdf01b74fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CDF94BDF01B74FA,
        GROUP_NAME,
        "count_rust_s_mailer_daemon_2cdf94bdf01b74fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cdf94bdf01b74fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cdf94bdf01b74fa)]
    fn reference_2cdf94bdf01b74fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cdf94bdf01b74fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1450d2567007d410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1450D2567007D410,
        GROUP_NAME,
        "count_rust_b_url_s_s_1450d2567007d410"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1450d2567007d410)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1450d2567007d410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1450d2567007d410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1450d2567007d410)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1450d2567007d410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1450d2567007d410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1450d2567007d410)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1450d2567007d410)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1450d2567007d410)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1450d2567007d410)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1450d2567007d410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1450d2567007d410)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1450d2567007d410)]
    fn rust_1450d2567007d410(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1450d2567007d410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1450d2567007d410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1450D2567007D410,
        GROUP_NAME,
        "count_rust_b_url_s_s_1450d2567007d410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1450d2567007d410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1450d2567007d410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1450d2567007d410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1450d2567007d410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1450d2567007d410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1450d2567007d410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1450d2567007d410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1450d2567007d410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1450d2567007d410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1450d2567007d410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1450d2567007d410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1450d2567007d410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1450d2567007d410)]
    fn reference_1450d2567007d410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1450d2567007d410"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69ba42c502b8372a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69BA42C502B8372A,
        GROUP_NAME,
        "count_pcre_w_bversion_b_69ba42c502b8372a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::space_run(args = (8usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::alternating(args = (10usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69ba42c502b8372a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69ba42c502b8372a)]
    fn native_69ba42c502b8372a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69ba42c502b8372a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69ba42c502b8372a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69BA42C502B8372A,
        GROUP_NAME,
        "count_rust_w_bversion_b_69ba42c502b8372a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69ba42c502b8372a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69ba42c502b8372a)]
    fn rust_69ba42c502b8372a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69ba42c502b8372a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69ba42c502b8372a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69BA42C502B8372A,
        GROUP_NAME,
        "count_rust_w_bversion_b_69ba42c502b8372a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69ba42c502b8372a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69ba42c502b8372a)]
    fn reference_69ba42c502b8372a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69ba42c502b8372a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c8b3f50adb7ac02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C8B3F50ADB7AC02,
        GROUP_NAME,
        "count_pcre_type_8c8b3f50adb7ac02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c8b3f50adb7ac02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c8b3f50adb7ac02)]
    fn native_8c8b3f50adb7ac02(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c8b3f50adb7ac02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c8b3f50adb7ac02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C8B3F50ADB7AC02, GROUP_NAME, "count_rust_type_8c8b3f50adb7ac02")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c8b3f50adb7ac02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c8b3f50adb7ac02)]
    fn rust_8c8b3f50adb7ac02(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c8b3f50adb7ac02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c8b3f50adb7ac02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C8B3F50ADB7AC02,
        GROUP_NAME,
        "count_rust_type_8c8b3f50adb7ac02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c8b3f50adb7ac02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c8b3f50adb7ac02)]
    fn reference_8c8b3f50adb7ac02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c8b3f50adb7ac02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_630b308ec3b9324d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_630B308EC3B9324D,
        GROUP_NAME,
        "count_pcre_d_1_3_d_630b308ec3b9324d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::space_run(args = (8usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::alternating(args = (10usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_630b308ec3b9324d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_630b308ec3b9324d)]
    fn native_630b308ec3b9324d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_630b308ec3b9324d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_630b308ec3b9324d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_630B308EC3B9324D,
        GROUP_NAME,
        "count_rust_d_1_3_d_630b308ec3b9324d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_630b308ec3b9324d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_630b308ec3b9324d)]
    fn rust_630b308ec3b9324d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_630b308ec3b9324d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_630b308ec3b9324d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_630B308EC3B9324D,
        GROUP_NAME,
        "count_rust_d_1_3_d_630b308ec3b9324d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_630b308ec3b9324d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_630b308ec3b9324d)]
    fn reference_630b308ec3b9324d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_630b308ec3b9324d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3609ad6cb9d7e805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3609AD6CB9D7E805,
        GROUP_NAME,
        "count_pcre_2_63_3609ad6cb9d7e805"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::space_run(args = (8usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::alternating(args = (10usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3609ad6cb9d7e805)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3609ad6cb9d7e805)]
    fn native_3609ad6cb9d7e805(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3609ad6cb9d7e805"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3609ad6cb9d7e805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3609AD6CB9D7E805, GROUP_NAME, "count_rust_2_63_3609ad6cb9d7e805")]
    #[bench::empty(args = (0usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3609ad6cb9d7e805)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3609ad6cb9d7e805)]
    fn rust_3609ad6cb9d7e805(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3609ad6cb9d7e805"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3609ad6cb9d7e805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3609AD6CB9D7E805,
        GROUP_NAME,
        "count_rust_2_63_3609ad6cb9d7e805"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3609ad6cb9d7e805)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3609ad6cb9d7e805)]
    fn reference_3609ad6cb9d7e805(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3609ad6cb9d7e805"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b6bed1e0dce33c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B6BED1E0DCE33C0,
        GROUP_NAME,
        "count_pcre_blank_blank_8b6bed1e0dce33c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b6bed1e0dce33c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b6bed1e0dce33c0)]
    fn native_8b6bed1e0dce33c0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b6bed1e0dce33c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b6bed1e0dce33c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B6BED1E0DCE33C0,
        GROUP_NAME,
        "count_rust_blank_blank_8b6bed1e0dce33c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b6bed1e0dce33c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b6bed1e0dce33c0)]
    fn rust_8b6bed1e0dce33c0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b6bed1e0dce33c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b6bed1e0dce33c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B6BED1E0DCE33C0,
        GROUP_NAME,
        "count_rust_blank_blank_8b6bed1e0dce33c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b6bed1e0dce33c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b6bed1e0dce33c0)]
    fn reference_8b6bed1e0dce33c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b6bed1e0dce33c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee85e4efec96a78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EE85E4EFEC96A78D, GROUP_NAME, "count_pcre_d_ee85e4efec96a78d")]
    #[bench::empty(args = (0usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee85e4efec96a78d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee85e4efec96a78d)]
    fn native_ee85e4efec96a78d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee85e4efec96a78d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee85e4efec96a78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE85E4EFEC96A78D, GROUP_NAME, "count_rust_d_ee85e4efec96a78d")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee85e4efec96a78d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee85e4efec96a78d)]
    fn rust_ee85e4efec96a78d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee85e4efec96a78d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee85e4efec96a78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE85E4EFEC96A78D,
        GROUP_NAME,
        "count_rust_d_ee85e4efec96a78d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee85e4efec96a78d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee85e4efec96a78d)]
    fn reference_ee85e4efec96a78d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee85e4efec96a78d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80437783e8d3c25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_80437783E8D3C25D, GROUP_NAME, "count_pcre_d_x_80437783e8d3c25d")]
    #[bench::empty(args = (0usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::space_run(args = (8usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::alternating(args = (10usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80437783e8d3c25d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80437783e8d3c25d)]
    fn native_80437783e8d3c25d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80437783e8d3c25d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80437783e8d3c25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80437783E8D3C25D, GROUP_NAME, "count_rust_d_x_80437783e8d3c25d")]
    #[bench::empty(args = (0usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80437783e8d3c25d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80437783e8d3c25d)]
    fn rust_80437783e8d3c25d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80437783e8d3c25d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80437783e8d3c25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80437783E8D3C25D,
        GROUP_NAME,
        "count_rust_d_x_80437783e8d3c25d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80437783e8d3c25d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80437783e8d3c25d)]
    fn reference_80437783e8d3c25d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80437783e8d3c25d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4b8705edba94db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4B8705EDBA94DB6,
        GROUP_NAME,
        "count_pcre_d_0_3_d_a4b8705edba94db6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4b8705edba94db6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4b8705edba94db6)]
    fn native_a4b8705edba94db6(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4b8705edba94db6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4b8705edba94db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4B8705EDBA94DB6,
        GROUP_NAME,
        "count_rust_d_0_3_d_a4b8705edba94db6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4b8705edba94db6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4b8705edba94db6)]
    fn rust_a4b8705edba94db6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4b8705edba94db6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4b8705edba94db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4B8705EDBA94DB6,
        GROUP_NAME,
        "count_rust_d_0_3_d_a4b8705edba94db6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4b8705edba94db6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4b8705edba94db6)]
    fn reference_a4b8705edba94db6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4b8705edba94db6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5974776c83bc1f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5974776C83BC1F9, GROUP_NAME, "count_rust_s_z_a5974776c83bc1f9")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5974776c83bc1f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5974776c83bc1f9)]
    fn rust_a5974776c83bc1f9(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5974776c83bc1f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5974776c83bc1f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5974776C83BC1F9,
        GROUP_NAME,
        "count_rust_s_z_a5974776c83bc1f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5974776c83bc1f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5974776c83bc1f9)]
    fn reference_a5974776c83bc1f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5974776c83bc1f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f959822ffd4b2bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F959822FFD4B2BF,
        GROUP_NAME,
        "count_rust_pattern_9f959822ffd4b2bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f959822ffd4b2bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f959822ffd4b2bf)]
    fn rust_9f959822ffd4b2bf(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f959822ffd4b2bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f959822ffd4b2bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F959822FFD4B2BF,
        GROUP_NAME,
        "count_rust_pattern_9f959822ffd4b2bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f959822ffd4b2bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f959822ffd4b2bf)]
    fn reference_9f959822ffd4b2bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f959822ffd4b2bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d150c474315ac6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2D150C474315AC6F, GROUP_NAME, "count_pcre_a_z_2d150c474315ac6f")]
    #[bench::empty(args = (0usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d150c474315ac6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d150c474315ac6f)]
    fn native_2d150c474315ac6f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d150c474315ac6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d150c474315ac6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D150C474315AC6F, GROUP_NAME, "count_rust_a_z_2d150c474315ac6f")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d150c474315ac6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d150c474315ac6f)]
    fn rust_2d150c474315ac6f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d150c474315ac6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d150c474315ac6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D150C474315AC6F,
        GROUP_NAME,
        "count_rust_a_z_2d150c474315ac6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d150c474315ac6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d150c474315ac6f)]
    fn reference_2d150c474315ac6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d150c474315ac6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3a7d17b5778d267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3A7D17B5778D267,
        GROUP_NAME,
        "count_pcre_s_s_s_s_c3a7d17b5778d267"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3a7d17b5778d267)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3a7d17b5778d267)]
    fn native_c3a7d17b5778d267(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3a7d17b5778d267"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3a7d17b5778d267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3A7D17B5778D267,
        GROUP_NAME,
        "count_rust_s_s_s_s_c3a7d17b5778d267"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3a7d17b5778d267)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3a7d17b5778d267)]
    fn rust_c3a7d17b5778d267(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3a7d17b5778d267"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3a7d17b5778d267(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3A7D17B5778D267,
        GROUP_NAME,
        "count_rust_s_s_s_s_c3a7d17b5778d267"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3a7d17b5778d267)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3a7d17b5778d267)]
    fn reference_c3a7d17b5778d267(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3a7d17b5778d267"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5dcd4340c8c2425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5DCD4340C8C2425,
        GROUP_NAME,
        "count_pcre_d_1_3_d_b5dcd4340c8c2425"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5dcd4340c8c2425)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5dcd4340c8c2425)]
    fn native_b5dcd4340c8c2425(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5dcd4340c8c2425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5dcd4340c8c2425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5DCD4340C8C2425,
        GROUP_NAME,
        "count_rust_d_1_3_d_b5dcd4340c8c2425"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5dcd4340c8c2425)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5dcd4340c8c2425)]
    fn rust_b5dcd4340c8c2425(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5dcd4340c8c2425"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5dcd4340c8c2425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5DCD4340C8C2425,
        GROUP_NAME,
        "count_rust_d_1_3_d_b5dcd4340c8c2425"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5dcd4340c8c2425)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5dcd4340c8c2425)]
    fn reference_b5dcd4340c8c2425(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5dcd4340c8c2425"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a041e62cf246f133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A041E62CF246F133,
        GROUP_NAME,
        "count_pcre_w_httpclient_d_d_a041e62cf246f133"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a041e62cf246f133)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a041e62cf246f133)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a041e62cf246f133)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a041e62cf246f133)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a041e62cf246f133)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a041e62cf246f133)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a041e62cf246f133)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a041e62cf246f133)]
    #[bench::space_run(args = (8usize), setup = setup_native_a041e62cf246f133)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a041e62cf246f133)]
    #[bench::alternating(args = (10usize), setup = setup_native_a041e62cf246f133)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a041e62cf246f133)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a041e62cf246f133)]
    fn native_a041e62cf246f133(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a041e62cf246f133"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a041e62cf246f133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A041E62CF246F133,
        GROUP_NAME,
        "count_rust_w_httpclient_d_d_a041e62cf246f133"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a041e62cf246f133)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a041e62cf246f133)]
    fn rust_a041e62cf246f133(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a041e62cf246f133"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a041e62cf246f133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A041E62CF246F133,
        GROUP_NAME,
        "count_rust_w_httpclient_d_d_a041e62cf246f133"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a041e62cf246f133)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a041e62cf246f133)]
    fn reference_a041e62cf246f133(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a041e62cf246f133"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1edf4bdba967f188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EDF4BDBA967F188,
        GROUP_NAME,
        "count_pcre_d_d_d_1edf4bdba967f188"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::space_run(args = (8usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::alternating(args = (10usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1edf4bdba967f188)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1edf4bdba967f188)]
    fn native_1edf4bdba967f188(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1edf4bdba967f188"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1edf4bdba967f188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1EDF4BDBA967F188, GROUP_NAME, "count_rust_d_d_d_1edf4bdba967f188")]
    #[bench::empty(args = (0usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1edf4bdba967f188)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1edf4bdba967f188)]
    fn rust_1edf4bdba967f188(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1edf4bdba967f188"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1edf4bdba967f188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EDF4BDBA967F188,
        GROUP_NAME,
        "count_rust_d_d_d_1edf4bdba967f188"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1edf4bdba967f188)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1edf4bdba967f188)]
    fn reference_1edf4bdba967f188(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1edf4bdba967f188"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c8a0190270ac70d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C8A0190270AC70D,
        GROUP_NAME,
        "count_pcre_d_x_d_4c8a0190270ac70d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c8a0190270ac70d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c8a0190270ac70d)]
    fn native_4c8a0190270ac70d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c8a0190270ac70d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c8a0190270ac70d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4C8A0190270AC70D, GROUP_NAME, "count_rust_d_x_d_4c8a0190270ac70d")]
    #[bench::empty(args = (0usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c8a0190270ac70d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c8a0190270ac70d)]
    fn rust_4c8a0190270ac70d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c8a0190270ac70d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c8a0190270ac70d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C8A0190270AC70D,
        GROUP_NAME,
        "count_rust_d_x_d_4c8a0190270ac70d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c8a0190270ac70d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c8a0190270ac70d)]
    fn reference_4c8a0190270ac70d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c8a0190270ac70d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9918ec059beeed8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9918EC059BEEED8,
        GROUP_NAME,
        "count_pcre_d_d_d_d_a9918ec059beeed8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9918ec059beeed8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9918ec059beeed8)]
    fn native_a9918ec059beeed8(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9918ec059beeed8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9918ec059beeed8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9918EC059BEEED8,
        GROUP_NAME,
        "count_rust_d_d_d_d_a9918ec059beeed8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9918ec059beeed8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9918ec059beeed8)]
    fn rust_a9918ec059beeed8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9918ec059beeed8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9918ec059beeed8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9918EC059BEEED8,
        GROUP_NAME,
        "count_rust_d_d_d_d_a9918ec059beeed8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9918ec059beeed8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9918ec059beeed8)]
    fn reference_a9918ec059beeed8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9918ec059beeed8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cfb3c2a15c69303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CFB3C2A15C69303,
        GROUP_NAME,
        "count_pcre_w_w_w_s_2cfb3c2a15c69303"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cfb3c2a15c69303)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cfb3c2a15c69303)]
    fn native_2cfb3c2a15c69303(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cfb3c2a15c69303"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cfb3c2a15c69303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CFB3C2A15C69303,
        GROUP_NAME,
        "count_rust_w_w_w_s_2cfb3c2a15c69303"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cfb3c2a15c69303)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cfb3c2a15c69303)]
    fn rust_2cfb3c2a15c69303(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cfb3c2a15c69303"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cfb3c2a15c69303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CFB3C2A15C69303,
        GROUP_NAME,
        "count_rust_w_w_w_s_2cfb3c2a15c69303"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cfb3c2a15c69303)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cfb3c2a15c69303)]
    fn reference_2cfb3c2a15c69303(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cfb3c2a15c69303"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0e94b9e693a5360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0E94B9E693A5360,
        GROUP_NAME,
        "count_pcre_d_10_s_d_e0e94b9e693a5360"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0e94b9e693a5360)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0e94b9e693a5360)]
    fn native_e0e94b9e693a5360(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0e94b9e693a5360"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0e94b9e693a5360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0E94B9E693A5360,
        GROUP_NAME,
        "count_rust_d_10_s_d_e0e94b9e693a5360"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0e94b9e693a5360)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0e94b9e693a5360)]
    fn rust_e0e94b9e693a5360(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0e94b9e693a5360"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0e94b9e693a5360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0E94B9E693A5360,
        GROUP_NAME,
        "count_rust_d_10_s_d_e0e94b9e693a5360"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0e94b9e693a5360)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0e94b9e693a5360)]
    fn reference_e0e94b9e693a5360(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0e94b9e693a5360"
        );
        std::hint::black_box(result)
    }
    fn setup_native_975ffcc1579bc049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_975FFCC1579BC049,
        GROUP_NAME,
        "count_pcre_d_9_10_d_975ffcc1579bc049"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::zero_run(args = (7usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::space_run(args = (8usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::newline_run(args = (9usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::alternating(args = (10usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_975ffcc1579bc049)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_975ffcc1579bc049)]
    fn native_975ffcc1579bc049(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_975ffcc1579bc049"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_975ffcc1579bc049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_975FFCC1579BC049,
        GROUP_NAME,
        "count_rust_d_9_10_d_975ffcc1579bc049"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::space_run(args = (8usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::alternating(args = (10usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_975ffcc1579bc049)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_975ffcc1579bc049)]
    fn rust_975ffcc1579bc049(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_975ffcc1579bc049"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_975ffcc1579bc049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_975FFCC1579BC049,
        GROUP_NAME,
        "count_rust_d_9_10_d_975ffcc1579bc049"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_975ffcc1579bc049)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_975ffcc1579bc049)]
    fn reference_975ffcc1579bc049(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_975ffcc1579bc049"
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
                criterion::BenchmarkId::new(NATIVE_4C41449D29EC27FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c41449d29ec27fb(regime);
                    bencher.iter(|| native_4c41449d29ec27fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C41449D29EC27FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c41449d29ec27fb(regime);
                    bencher.iter(|| rust_4c41449d29ec27fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C41449D29EC27FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c41449d29ec27fb(regime);
                    bencher.iter(|| reference_4c41449d29ec27fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_649512B93D1A50A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_649512b93d1a50a3(regime);
                    bencher.iter(|| native_649512b93d1a50a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_649512B93D1A50A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_649512b93d1a50a3(regime);
                    bencher.iter(|| rust_649512b93d1a50a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_649512B93D1A50A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_649512b93d1a50a3(regime);
                    bencher.iter(|| reference_649512b93d1a50a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E36BFB8AA2FACE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e36bfb8aa2face3(regime);
                    bencher.iter(|| native_8e36bfb8aa2face3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E36BFB8AA2FACE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e36bfb8aa2face3(regime);
                    bencher.iter(|| rust_8e36bfb8aa2face3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E36BFB8AA2FACE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e36bfb8aa2face3(regime);
                    bencher.iter(|| reference_8e36bfb8aa2face3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1F2BA4AA787F4CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1f2ba4aa787f4cb(regime);
                    bencher.iter(|| native_e1f2ba4aa787f4cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1F2BA4AA787F4CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1f2ba4aa787f4cb(regime);
                    bencher.iter(|| rust_e1f2ba4aa787f4cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1F2BA4AA787F4CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1f2ba4aa787f4cb(regime);
                    bencher.iter(|| reference_e1f2ba4aa787f4cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_996B958BE9396368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_996b958be9396368(regime);
                    bencher.iter(|| native_996b958be9396368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_996B958BE9396368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_996b958be9396368(regime);
                    bencher.iter(|| rust_996b958be9396368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_996B958BE9396368.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_996b958be9396368(regime);
                    bencher.iter(|| reference_996b958be9396368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4FA7D6ECB00F1FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4fa7d6ecb00f1fe(regime);
                    bencher.iter(|| native_d4fa7d6ecb00f1fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4FA7D6ECB00F1FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4fa7d6ecb00f1fe(regime);
                    bencher.iter(|| rust_d4fa7d6ecb00f1fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4FA7D6ECB00F1FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4fa7d6ecb00f1fe(regime);
                    bencher.iter(|| reference_d4fa7d6ecb00f1fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5089C8511ECAF14C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5089c8511ecaf14c(regime);
                    bencher.iter(|| native_5089c8511ecaf14c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5089C8511ECAF14C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5089c8511ecaf14c(regime);
                    bencher.iter(|| rust_5089c8511ecaf14c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5089C8511ECAF14C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5089c8511ecaf14c(regime);
                    bencher.iter(|| reference_5089c8511ecaf14c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8555C6C0549B176D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8555c6c0549b176d(regime);
                    bencher.iter(|| rust_8555c6c0549b176d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8555C6C0549B176D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8555c6c0549b176d(regime);
                    bencher.iter(|| reference_8555c6c0549b176d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37EBCD60B479A0D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37ebcd60b479a0d8(regime);
                    bencher.iter(|| native_37ebcd60b479a0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37EBCD60B479A0D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37ebcd60b479a0d8(regime);
                    bencher.iter(|| rust_37ebcd60b479a0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37EBCD60B479A0D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37ebcd60b479a0d8(regime);
                    bencher.iter(|| reference_37ebcd60b479a0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58371F0C5156820F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58371f0c5156820f(regime);
                    bencher.iter(|| native_58371f0c5156820f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58371F0C5156820F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58371f0c5156820f(regime);
                    bencher.iter(|| rust_58371f0c5156820f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58371F0C5156820F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58371f0c5156820f(regime);
                    bencher.iter(|| reference_58371f0c5156820f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CDF94BDF01B74FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cdf94bdf01b74fa(regime);
                    bencher.iter(|| native_2cdf94bdf01b74fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CDF94BDF01B74FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cdf94bdf01b74fa(regime);
                    bencher.iter(|| rust_2cdf94bdf01b74fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CDF94BDF01B74FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cdf94bdf01b74fa(regime);
                    bencher.iter(|| reference_2cdf94bdf01b74fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1450D2567007D410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1450d2567007d410(regime);
                    bencher.iter(|| rust_1450d2567007d410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1450D2567007D410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1450d2567007d410(regime);
                    bencher.iter(|| reference_1450d2567007d410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69BA42C502B8372A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69ba42c502b8372a(regime);
                    bencher.iter(|| native_69ba42c502b8372a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69BA42C502B8372A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69ba42c502b8372a(regime);
                    bencher.iter(|| rust_69ba42c502b8372a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69BA42C502B8372A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69ba42c502b8372a(regime);
                    bencher.iter(|| reference_69ba42c502b8372a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C8B3F50ADB7AC02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c8b3f50adb7ac02(regime);
                    bencher.iter(|| native_8c8b3f50adb7ac02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C8B3F50ADB7AC02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c8b3f50adb7ac02(regime);
                    bencher.iter(|| rust_8c8b3f50adb7ac02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C8B3F50ADB7AC02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c8b3f50adb7ac02(regime);
                    bencher.iter(|| reference_8c8b3f50adb7ac02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_630B308EC3B9324D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_630b308ec3b9324d(regime);
                    bencher.iter(|| native_630b308ec3b9324d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_630B308EC3B9324D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_630b308ec3b9324d(regime);
                    bencher.iter(|| rust_630b308ec3b9324d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_630B308EC3B9324D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_630b308ec3b9324d(regime);
                    bencher.iter(|| reference_630b308ec3b9324d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3609AD6CB9D7E805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3609ad6cb9d7e805(regime);
                    bencher.iter(|| native_3609ad6cb9d7e805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3609AD6CB9D7E805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3609ad6cb9d7e805(regime);
                    bencher.iter(|| rust_3609ad6cb9d7e805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3609AD6CB9D7E805.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3609ad6cb9d7e805(regime);
                    bencher.iter(|| reference_3609ad6cb9d7e805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B6BED1E0DCE33C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b6bed1e0dce33c0(regime);
                    bencher.iter(|| native_8b6bed1e0dce33c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B6BED1E0DCE33C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b6bed1e0dce33c0(regime);
                    bencher.iter(|| rust_8b6bed1e0dce33c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B6BED1E0DCE33C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b6bed1e0dce33c0(regime);
                    bencher.iter(|| reference_8b6bed1e0dce33c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE85E4EFEC96A78D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee85e4efec96a78d(regime);
                    bencher.iter(|| native_ee85e4efec96a78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE85E4EFEC96A78D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee85e4efec96a78d(regime);
                    bencher.iter(|| rust_ee85e4efec96a78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE85E4EFEC96A78D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee85e4efec96a78d(regime);
                    bencher.iter(|| reference_ee85e4efec96a78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80437783E8D3C25D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80437783e8d3c25d(regime);
                    bencher.iter(|| native_80437783e8d3c25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80437783E8D3C25D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80437783e8d3c25d(regime);
                    bencher.iter(|| rust_80437783e8d3c25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80437783E8D3C25D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80437783e8d3c25d(regime);
                    bencher.iter(|| reference_80437783e8d3c25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4B8705EDBA94DB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4b8705edba94db6(regime);
                    bencher.iter(|| native_a4b8705edba94db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4B8705EDBA94DB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4b8705edba94db6(regime);
                    bencher.iter(|| rust_a4b8705edba94db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4B8705EDBA94DB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4b8705edba94db6(regime);
                    bencher.iter(|| reference_a4b8705edba94db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5974776C83BC1F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5974776c83bc1f9(regime);
                    bencher.iter(|| rust_a5974776c83bc1f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5974776C83BC1F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5974776c83bc1f9(regime);
                    bencher.iter(|| reference_a5974776c83bc1f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F959822FFD4B2BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f959822ffd4b2bf(regime);
                    bencher.iter(|| rust_9f959822ffd4b2bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F959822FFD4B2BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f959822ffd4b2bf(regime);
                    bencher.iter(|| reference_9f959822ffd4b2bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D150C474315AC6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d150c474315ac6f(regime);
                    bencher.iter(|| native_2d150c474315ac6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D150C474315AC6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d150c474315ac6f(regime);
                    bencher.iter(|| rust_2d150c474315ac6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D150C474315AC6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d150c474315ac6f(regime);
                    bencher.iter(|| reference_2d150c474315ac6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3A7D17B5778D267.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3a7d17b5778d267(regime);
                    bencher.iter(|| native_c3a7d17b5778d267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3A7D17B5778D267.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3a7d17b5778d267(regime);
                    bencher.iter(|| rust_c3a7d17b5778d267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3A7D17B5778D267.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3a7d17b5778d267(regime);
                    bencher.iter(|| reference_c3a7d17b5778d267(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5DCD4340C8C2425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5dcd4340c8c2425(regime);
                    bencher.iter(|| native_b5dcd4340c8c2425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5DCD4340C8C2425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5dcd4340c8c2425(regime);
                    bencher.iter(|| rust_b5dcd4340c8c2425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5DCD4340C8C2425.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5dcd4340c8c2425(regime);
                    bencher.iter(|| reference_b5dcd4340c8c2425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A041E62CF246F133.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a041e62cf246f133(regime);
                    bencher.iter(|| native_a041e62cf246f133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A041E62CF246F133.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a041e62cf246f133(regime);
                    bencher.iter(|| rust_a041e62cf246f133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A041E62CF246F133.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a041e62cf246f133(regime);
                    bencher.iter(|| reference_a041e62cf246f133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EDF4BDBA967F188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1edf4bdba967f188(regime);
                    bencher.iter(|| native_1edf4bdba967f188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EDF4BDBA967F188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1edf4bdba967f188(regime);
                    bencher.iter(|| rust_1edf4bdba967f188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EDF4BDBA967F188.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1edf4bdba967f188(regime);
                    bencher.iter(|| reference_1edf4bdba967f188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C8A0190270AC70D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c8a0190270ac70d(regime);
                    bencher.iter(|| native_4c8a0190270ac70d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C8A0190270AC70D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c8a0190270ac70d(regime);
                    bencher.iter(|| rust_4c8a0190270ac70d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C8A0190270AC70D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c8a0190270ac70d(regime);
                    bencher.iter(|| reference_4c8a0190270ac70d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9918EC059BEEED8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9918ec059beeed8(regime);
                    bencher.iter(|| native_a9918ec059beeed8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9918EC059BEEED8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9918ec059beeed8(regime);
                    bencher.iter(|| rust_a9918ec059beeed8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9918EC059BEEED8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9918ec059beeed8(regime);
                    bencher.iter(|| reference_a9918ec059beeed8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CFB3C2A15C69303.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cfb3c2a15c69303(regime);
                    bencher.iter(|| native_2cfb3c2a15c69303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CFB3C2A15C69303.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cfb3c2a15c69303(regime);
                    bencher.iter(|| rust_2cfb3c2a15c69303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CFB3C2A15C69303.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cfb3c2a15c69303(regime);
                    bencher.iter(|| reference_2cfb3c2a15c69303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0E94B9E693A5360.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0e94b9e693a5360(regime);
                    bencher.iter(|| native_e0e94b9e693a5360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0E94B9E693A5360.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0e94b9e693a5360(regime);
                    bencher.iter(|| rust_e0e94b9e693a5360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0E94B9E693A5360.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0e94b9e693a5360(regime);
                    bencher.iter(|| reference_e0e94b9e693a5360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_975FFCC1579BC049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_975ffcc1579bc049(regime);
                    bencher.iter(|| native_975ffcc1579bc049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_975FFCC1579BC049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_975ffcc1579bc049(regime);
                    bencher.iter(|| rust_975ffcc1579bc049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_975FFCC1579BC049.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_975ffcc1579bc049(regime);
                    bencher.iter(|| reference_975ffcc1579bc049(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4C41449D29EC27FB , RUST_4C41449D29EC27FB , REFERENCE_4C41449D29EC27FB , NATIVE_649512B93D1A50A3 , RUST_649512B93D1A50A3 , REFERENCE_649512B93D1A50A3 , NATIVE_8E36BFB8AA2FACE3 , RUST_8E36BFB8AA2FACE3 , REFERENCE_8E36BFB8AA2FACE3 , NATIVE_E1F2BA4AA787F4CB , RUST_E1F2BA4AA787F4CB , REFERENCE_E1F2BA4AA787F4CB , NATIVE_996B958BE9396368 , RUST_996B958BE9396368 , REFERENCE_996B958BE9396368 , NATIVE_D4FA7D6ECB00F1FE , RUST_D4FA7D6ECB00F1FE , REFERENCE_D4FA7D6ECB00F1FE , NATIVE_5089C8511ECAF14C , RUST_5089C8511ECAF14C , REFERENCE_5089C8511ECAF14C , RUST_8555C6C0549B176D , REFERENCE_8555C6C0549B176D , NATIVE_37EBCD60B479A0D8 , RUST_37EBCD60B479A0D8 , REFERENCE_37EBCD60B479A0D8 , NATIVE_58371F0C5156820F , RUST_58371F0C5156820F , REFERENCE_58371F0C5156820F , NATIVE_2CDF94BDF01B74FA , RUST_2CDF94BDF01B74FA , REFERENCE_2CDF94BDF01B74FA , RUST_1450D2567007D410 , REFERENCE_1450D2567007D410 , NATIVE_69BA42C502B8372A , RUST_69BA42C502B8372A , REFERENCE_69BA42C502B8372A , NATIVE_8C8B3F50ADB7AC02 , RUST_8C8B3F50ADB7AC02 , REFERENCE_8C8B3F50ADB7AC02 , NATIVE_630B308EC3B9324D , RUST_630B308EC3B9324D , REFERENCE_630B308EC3B9324D , NATIVE_3609AD6CB9D7E805 , RUST_3609AD6CB9D7E805 , REFERENCE_3609AD6CB9D7E805 , NATIVE_8B6BED1E0DCE33C0 , RUST_8B6BED1E0DCE33C0 , REFERENCE_8B6BED1E0DCE33C0 , NATIVE_EE85E4EFEC96A78D , RUST_EE85E4EFEC96A78D , REFERENCE_EE85E4EFEC96A78D , NATIVE_80437783E8D3C25D , RUST_80437783E8D3C25D , REFERENCE_80437783E8D3C25D , NATIVE_A4B8705EDBA94DB6 , RUST_A4B8705EDBA94DB6 , REFERENCE_A4B8705EDBA94DB6 , RUST_A5974776C83BC1F9 , REFERENCE_A5974776C83BC1F9 , RUST_9F959822FFD4B2BF , REFERENCE_9F959822FFD4B2BF , NATIVE_2D150C474315AC6F , RUST_2D150C474315AC6F , REFERENCE_2D150C474315AC6F , NATIVE_C3A7D17B5778D267 , RUST_C3A7D17B5778D267 , REFERENCE_C3A7D17B5778D267 , NATIVE_B5DCD4340C8C2425 , RUST_B5DCD4340C8C2425 , REFERENCE_B5DCD4340C8C2425 , NATIVE_A041E62CF246F133 , RUST_A041E62CF246F133 , REFERENCE_A041E62CF246F133 , NATIVE_1EDF4BDBA967F188 , RUST_1EDF4BDBA967F188 , REFERENCE_1EDF4BDBA967F188 , NATIVE_4C8A0190270AC70D , RUST_4C8A0190270AC70D , REFERENCE_4C8A0190270AC70D , NATIVE_A9918EC059BEEED8 , RUST_A9918EC059BEEED8 , REFERENCE_A9918EC059BEEED8 , NATIVE_2CFB3C2A15C69303 , RUST_2CFB3C2A15C69303 , REFERENCE_2CFB3C2A15C69303 , NATIVE_E0E94B9E693A5360 , RUST_E0E94B9E693A5360 , REFERENCE_E0E94B9E693A5360 , NATIVE_975FFCC1579BC049 , RUST_975FFCC1579BC049 , REFERENCE_975FFCC1579BC049] , } , } ,);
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
