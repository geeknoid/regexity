//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_003";
regexity::regex!(Native0, "^[a-zA-Z0-9 ]+$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[a-zA-Z0-9 ]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[A-Z0-9 ]+$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[A-Z0-9 ]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z_-]+$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-zA-Z_-]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-zA-Z0-9.:-]+$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z0-9.:-]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-zA-Z0-9_$]+$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-zA-Z0-9_$]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A[a-zA-Z0-9]+\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A[a-zA-Z0-9]+\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[a-zA-Z_,-]+$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-zA-Z_,-]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-z0-9!#$%&'*.^_`|~-]+$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-z0-9!#$%&'*.^_`|~-]+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[A-Fa-f0-9]+$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[A-Fa-f0-9]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\A[!#$%&'*+\\-^_`|~0-9A-Za-z]+\\z",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\A[!#$%&'*+\\-^_`|~0-9A-Za-z]+\\z", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[a-zA-Z0-9_ -]+$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[a-zA-Z0-9_ -]+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\A[[:alnum:]]+\\z", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\A[[:alnum:]]+\\z", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[A-Za-z0-9._/-]+$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[A-Za-z0-9._/-]+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-zA-Z._-]+$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-zA-Z._-]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-zA-Z0-9\\_]+$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-zA-Z0-9\\_]+$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[A-z0-9\\/_-]+$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[A-z0-9\\/_-]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[0-9]+[WMY]$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[0-9]+[WMY]$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[0-9]+[MG]$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[0-9]+[MG]$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[0-9]+[a-zA-Z]+$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[0-9]+[a-zA-Z]+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[0-9]+\\.+[0-9]+\\.[0-9]+$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[0-9]+\\.+[0-9]+\\.[0-9]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[0-9.]+[a-z0-9-]*$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[0-9.]+[a-z0-9-]*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[A-Z0-9]+ ((UID )?[A-Z]+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[A-Z0-9]+ ((UID )?[A-Z]+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-z\\-]+:\\/\\/", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-z\\-]+:\\/\\/", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-zA-Z_-]+:\\/\\/", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-zA-Z_-]+:\\/\\/", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[fhtps]+:\\/\\/", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[fhtps]+:\\/\\/", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[a-z0-9+\\-.]+://", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[a-z0-9+\\-.]+://", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[a-z_]+\\.php$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[a-z_]+\\.php$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[A-Za-z0-9_]+Widget$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[A-Za-z0-9_]+Widget$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[a-z0-9]+\\.[a-z0-9]+$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[a-z0-9]+\\.[a-z0-9]+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[0-9]+\\-[0-9]+$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[0-9]+\\-[0-9]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^[a-z0-9_\\-]+\\/\\/[a-z0-9_\\-]+$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[a-z0-9_\\-]+\\/\\/[a-z0-9_\\-]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^[a-z0-9!#$&.+^_-]+\\/[a-z0-9!#$&.+^_-]+$",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^[a-z0-9!#$&.+^_-]+\\/[a-z0-9!#$&.+^_-]+$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11484usize,
        id: "b25f057f749cb374",
        pattern: "^[a-zA-Z0-9 ]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/Telnyx/TelnyxTransport.php",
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
        index: 11143usize,
        id: "b5462781e3594764",
        pattern: "^[A-Z0-9 ]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 11593usize,
        id: "b605b462d653c21a",
        pattern: "^[a-zA-Z_-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/list.php",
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
        index: 11504usize,
        id: "ba81cab5979404b5",
        pattern: "^[a-zA-Z0-9.:-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_smtp.php",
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
        index: 11527usize,
        id: "baf03a02d10c9e29",
        pattern: "^[a-zA-Z0-9_$]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Query/Grammars/SqlServerGrammar.php",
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
        index: 7146usize,
        id: "c22cd10a95280241",
        pattern: "\\A[a-zA-Z0-9]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 11592usize,
        id: "c3aca74ca04f8050",
        pattern: "^[a-zA-Z_,-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/list.php",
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
        index: 11436usize,
        id: "c7c4817d4ab09ee2",
        pattern: "^[a-z0-9!#$%&'*.^_`|~-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpFoundation/HeaderUtils.php",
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
        index: 11142usize,
        id: "d56e2c36043af61c",
        pattern: "^[A-Fa-f0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/ramsey/uuid/blob/da5b521600a707d2dd097598464bd3090de850f5/src/Type/Hexadecimal.php",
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
        index: 7094usize,
        id: "d9d77f87e172f676",
        pattern: "\\A[!#$%&'*+\\-^_`|~0-9A-Za-z]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Service/SessionServiceProvider.php",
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
        index: 11526usize,
        id: "dd9503634bbd996a",
        pattern: "^[a-zA-Z0-9_ -]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 7114usize,
        id: "e1739f63a9f08a3e",
        pattern: "\\A[[:alnum:]]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/tag.rb",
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
        index: 11177usize,
        id: "ec24c1483937758d",
        pattern: "^[A-Za-z0-9._/-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/Morpheus/Morpheus.php",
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
        index: 11483usize,
        id: "f9dc127ae26eb540",
        pattern: "^[a-zA-Z._-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 11516usize,
        id: "fe6d65ea22825db7",
        pattern: "^[a-zA-Z0-9\\_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/tailor/classes/BlueprintVerifier.php",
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
        index: 11215usize,
        id: "fef7512987b367a3",
        pattern: "^[A-z0-9\\/_-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-theme.php",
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
        index: 11051usize,
        id: "4bc7d8895e2740b5",
        pattern: "^[0-9]+[WMY]$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/search.php",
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
        index: 11050usize,
        id: "cda837fb20fb3308",
        pattern: "^[0-9]+[MG]$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/Role.php",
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
        index: 11052usize,
        id: "f9bf68dca8582037",
        pattern: "^[0-9]+[a-zA-Z]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Engines/Pbxt.php",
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
        index: 11054usize,
        id: "cebe3f246f85230b",
        pattern: "^[0-9]+\\.+[0-9]+\\.[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/ServersController.php",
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
        index: 11023usize,
        id: "a8bd7b7fcc656689",
        pattern: "^[0-9.]+[a-z0-9-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/bin/update.sh",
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
        index: 11147usize,
        id: "cf34fa67bb475110",
        pattern: "^[A-Z0-9]+ ((UID )?[A-Z]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 11611usize,
        id: "941274795191529d",
        pattern: "^[a-z\\-]+:\\/\\/",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Routing/Router.php",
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
        index: 11594usize,
        id: "ab2586c0a44f5018",
        pattern: "^[a-zA-Z_-]+:\\/\\/",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/Referrers/functions.php",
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
        index: 11672usize,
        id: "e1869b741fd20d11",
        pattern: "^[fhtps]+:\\/\\/",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_base_replacer.php",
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
        index: 11440usize,
        id: "fa06c781149f34cc",
        pattern: "^[a-z0-9+\\-.]+://",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/File/FileHelper.php",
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
        index: 11663usize,
        id: "442d0c9b6dfa53ad",
        pattern: "^[a-z_]+\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/InsertEdit.php",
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
        index: 11187usize,
        id: "b227552092d2abbb",
        pattern: "^[A-Za-z0-9_]+Widget$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/DashboardsController.php",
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
        index: 11464usize,
        id: "12ab09a412fc18a7",
        pattern: "^[a-z0-9]+\\.[a-z0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/Response.php",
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
        index: 11053usize,
        id: "2122c56b8140c87a",
        pattern: "^[0-9]+\\-[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Queue/Console/RetryCommand.php",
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
        index: 11476usize,
        id: "4bbe32e79fc46de3",
        pattern: "^[a-z0-9_\\-]+\\/\\/[a-z0-9_\\-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-block-templates-registry.php",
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
        index: 11438usize,
        id: "a8cf57315fdbb898",
        pattern: "^[a-z0-9!#$&.+^_-]+\\/[a-z0-9!#$&.+^_-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
    fn setup_native_b25f057f749cb374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B25F057F749CB374,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_b25f057f749cb374"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b25f057f749cb374)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b25f057f749cb374)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b25f057f749cb374)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b25f057f749cb374)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b25f057f749cb374)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b25f057f749cb374)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b25f057f749cb374)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b25f057f749cb374)]
    #[bench::space_run(args = (8usize), setup = setup_native_b25f057f749cb374)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b25f057f749cb374)]
    #[bench::alternating(args = (10usize), setup = setup_native_b25f057f749cb374)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b25f057f749cb374)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b25f057f749cb374)]
    fn native_b25f057f749cb374(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b25f057f749cb374"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b25f057f749cb374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B25F057F749CB374,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b25f057f749cb374"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b25f057f749cb374)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b25f057f749cb374)]
    fn rust_b25f057f749cb374(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b25f057f749cb374"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b25f057f749cb374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B25F057F749CB374,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b25f057f749cb374"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b25f057f749cb374)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b25f057f749cb374)]
    fn reference_b25f057f749cb374(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b25f057f749cb374"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5462781e3594764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5462781E3594764,
        GROUP_NAME,
        "count_pcre_a_z0_9_b5462781e3594764"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5462781e3594764)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5462781e3594764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5462781e3594764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5462781e3594764)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5462781e3594764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5462781e3594764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5462781e3594764)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5462781e3594764)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5462781e3594764)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5462781e3594764)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5462781e3594764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5462781e3594764)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5462781e3594764)]
    fn native_b5462781e3594764(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5462781e3594764"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5462781e3594764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5462781E3594764,
        GROUP_NAME,
        "count_rust_a_z0_9_b5462781e3594764"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5462781e3594764)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5462781e3594764)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5462781e3594764)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5462781e3594764)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5462781e3594764)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5462781e3594764)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5462781e3594764)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5462781e3594764)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5462781e3594764)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5462781e3594764)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5462781e3594764)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5462781e3594764)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5462781e3594764)]
    fn rust_b5462781e3594764(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5462781e3594764"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5462781e3594764(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5462781E3594764,
        GROUP_NAME,
        "count_rust_a_z0_9_b5462781e3594764"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5462781e3594764)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5462781e3594764)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5462781e3594764)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5462781e3594764)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5462781e3594764)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5462781e3594764)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5462781e3594764)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5462781e3594764)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5462781e3594764)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5462781e3594764)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5462781e3594764)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5462781e3594764)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5462781e3594764)]
    fn reference_b5462781e3594764(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5462781e3594764"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b605b462d653c21a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B605B462D653C21A,
        GROUP_NAME,
        "count_pcre_a_za_z_b605b462d653c21a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b605b462d653c21a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b605b462d653c21a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b605b462d653c21a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b605b462d653c21a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b605b462d653c21a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b605b462d653c21a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b605b462d653c21a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b605b462d653c21a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b605b462d653c21a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b605b462d653c21a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b605b462d653c21a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b605b462d653c21a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b605b462d653c21a)]
    fn native_b605b462d653c21a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b605b462d653c21a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b605b462d653c21a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B605B462D653C21A,
        GROUP_NAME,
        "count_rust_a_za_z_b605b462d653c21a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b605b462d653c21a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b605b462d653c21a)]
    fn rust_b605b462d653c21a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b605b462d653c21a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b605b462d653c21a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B605B462D653C21A,
        GROUP_NAME,
        "count_rust_a_za_z_b605b462d653c21a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b605b462d653c21a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b605b462d653c21a)]
    fn reference_b605b462d653c21a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b605b462d653c21a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba81cab5979404b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA81CAB5979404B5,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_ba81cab5979404b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba81cab5979404b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba81cab5979404b5)]
    fn native_ba81cab5979404b5(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba81cab5979404b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba81cab5979404b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA81CAB5979404B5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ba81cab5979404b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba81cab5979404b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba81cab5979404b5)]
    fn rust_ba81cab5979404b5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba81cab5979404b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba81cab5979404b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA81CAB5979404B5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ba81cab5979404b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba81cab5979404b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba81cab5979404b5)]
    fn reference_ba81cab5979404b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba81cab5979404b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baf03a02d10c9e29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAF03A02D10C9E29,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_baf03a02d10c9e29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::space_run(args = (8usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::alternating(args = (10usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baf03a02d10c9e29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baf03a02d10c9e29)]
    fn native_baf03a02d10c9e29(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baf03a02d10c9e29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baf03a02d10c9e29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAF03A02D10C9E29,
        GROUP_NAME,
        "count_rust_a_za_z0_9_baf03a02d10c9e29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baf03a02d10c9e29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baf03a02d10c9e29)]
    fn rust_baf03a02d10c9e29(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baf03a02d10c9e29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baf03a02d10c9e29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAF03A02D10C9E29,
        GROUP_NAME,
        "count_rust_a_za_z0_9_baf03a02d10c9e29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baf03a02d10c9e29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baf03a02d10c9e29)]
    fn reference_baf03a02d10c9e29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baf03a02d10c9e29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c22cd10a95280241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C22CD10A95280241,
        GROUP_NAME,
        "count_rust_a_a_za_z0_c22cd10a95280241"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c22cd10a95280241)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c22cd10a95280241)]
    fn rust_c22cd10a95280241(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c22cd10a95280241"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c22cd10a95280241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C22CD10A95280241,
        GROUP_NAME,
        "count_rust_a_a_za_z0_c22cd10a95280241"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c22cd10a95280241)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c22cd10a95280241)]
    fn reference_c22cd10a95280241(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c22cd10a95280241"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3aca74ca04f8050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3ACA74CA04F8050,
        GROUP_NAME,
        "count_pcre_a_za_z_c3aca74ca04f8050"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3aca74ca04f8050)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3aca74ca04f8050)]
    fn native_c3aca74ca04f8050(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3aca74ca04f8050"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3aca74ca04f8050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3ACA74CA04F8050,
        GROUP_NAME,
        "count_rust_a_za_z_c3aca74ca04f8050"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3aca74ca04f8050)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3aca74ca04f8050)]
    fn rust_c3aca74ca04f8050(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3aca74ca04f8050"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3aca74ca04f8050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3ACA74CA04F8050,
        GROUP_NAME,
        "count_rust_a_za_z_c3aca74ca04f8050"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3aca74ca04f8050)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3aca74ca04f8050)]
    fn reference_c3aca74ca04f8050(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3aca74ca04f8050"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7c4817d4ab09ee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7C4817D4AB09EE2,
        GROUP_NAME,
        "count_pcre_a_z0_9_c7c4817d4ab09ee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7c4817d4ab09ee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7c4817d4ab09ee2)]
    fn native_c7c4817d4ab09ee2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7c4817d4ab09ee2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7c4817d4ab09ee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7C4817D4AB09EE2,
        GROUP_NAME,
        "count_rust_a_z0_9_c7c4817d4ab09ee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7c4817d4ab09ee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7c4817d4ab09ee2)]
    fn rust_c7c4817d4ab09ee2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7c4817d4ab09ee2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7c4817d4ab09ee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7C4817D4AB09EE2,
        GROUP_NAME,
        "count_rust_a_z0_9_c7c4817d4ab09ee2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7c4817d4ab09ee2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7c4817d4ab09ee2)]
    fn reference_c7c4817d4ab09ee2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7c4817d4ab09ee2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d56e2c36043af61c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D56E2C36043AF61C,
        GROUP_NAME,
        "count_pcre_a_fa_f0_9_d56e2c36043af61c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d56e2c36043af61c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d56e2c36043af61c)]
    fn native_d56e2c36043af61c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d56e2c36043af61c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d56e2c36043af61c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D56E2C36043AF61C,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_d56e2c36043af61c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d56e2c36043af61c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d56e2c36043af61c)]
    fn rust_d56e2c36043af61c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d56e2c36043af61c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d56e2c36043af61c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D56E2C36043AF61C,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_d56e2c36043af61c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d56e2c36043af61c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d56e2c36043af61c)]
    fn reference_d56e2c36043af61c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d56e2c36043af61c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9d77f87e172f676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9D77F87E172F676,
        GROUP_NAME,
        "count_rust_a_0_9a_za_d9d77f87e172f676"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9d77f87e172f676)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9d77f87e172f676)]
    fn rust_d9d77f87e172f676(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9d77f87e172f676"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9d77f87e172f676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9D77F87E172F676,
        GROUP_NAME,
        "count_rust_a_0_9a_za_d9d77f87e172f676"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9d77f87e172f676)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9d77f87e172f676)]
    fn reference_d9d77f87e172f676(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9d77f87e172f676"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd9503634bbd996a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD9503634BBD996A,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_dd9503634bbd996a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd9503634bbd996a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd9503634bbd996a)]
    fn native_dd9503634bbd996a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd9503634bbd996a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd9503634bbd996a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD9503634BBD996A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dd9503634bbd996a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd9503634bbd996a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd9503634bbd996a)]
    fn rust_dd9503634bbd996a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd9503634bbd996a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd9503634bbd996a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD9503634BBD996A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dd9503634bbd996a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd9503634bbd996a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd9503634bbd996a)]
    fn reference_dd9503634bbd996a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd9503634bbd996a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1739f63a9f08a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1739F63A9F08A3E,
        GROUP_NAME,
        "count_rust_a_alnum_z_e1739f63a9f08a3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1739f63a9f08a3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1739f63a9f08a3e)]
    fn rust_e1739f63a9f08a3e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1739f63a9f08a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1739f63a9f08a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1739F63A9F08A3E,
        GROUP_NAME,
        "count_rust_a_alnum_z_e1739f63a9f08a3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1739f63a9f08a3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1739f63a9f08a3e)]
    fn reference_e1739f63a9f08a3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1739f63a9f08a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec24c1483937758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC24C1483937758D,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_ec24c1483937758d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec24c1483937758d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec24c1483937758d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec24c1483937758d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec24c1483937758d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec24c1483937758d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec24c1483937758d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec24c1483937758d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec24c1483937758d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec24c1483937758d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec24c1483937758d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec24c1483937758d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec24c1483937758d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec24c1483937758d)]
    fn native_ec24c1483937758d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec24c1483937758d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec24c1483937758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC24C1483937758D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ec24c1483937758d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec24c1483937758d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec24c1483937758d)]
    fn rust_ec24c1483937758d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec24c1483937758d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec24c1483937758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC24C1483937758D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ec24c1483937758d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec24c1483937758d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec24c1483937758d)]
    fn reference_ec24c1483937758d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec24c1483937758d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9dc127ae26eb540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9DC127AE26EB540,
        GROUP_NAME,
        "count_pcre_a_za_z_f9dc127ae26eb540"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9dc127ae26eb540)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9dc127ae26eb540)]
    fn native_f9dc127ae26eb540(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9dc127ae26eb540"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9dc127ae26eb540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9DC127AE26EB540,
        GROUP_NAME,
        "count_rust_a_za_z_f9dc127ae26eb540"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9dc127ae26eb540)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9dc127ae26eb540)]
    fn rust_f9dc127ae26eb540(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9dc127ae26eb540"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9dc127ae26eb540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9DC127AE26EB540,
        GROUP_NAME,
        "count_rust_a_za_z_f9dc127ae26eb540"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9dc127ae26eb540)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9dc127ae26eb540)]
    fn reference_f9dc127ae26eb540(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9dc127ae26eb540"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe6d65ea22825db7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE6D65EA22825DB7,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_fe6d65ea22825db7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe6d65ea22825db7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe6d65ea22825db7)]
    fn native_fe6d65ea22825db7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe6d65ea22825db7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe6d65ea22825db7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE6D65EA22825DB7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fe6d65ea22825db7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe6d65ea22825db7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe6d65ea22825db7)]
    fn rust_fe6d65ea22825db7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe6d65ea22825db7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe6d65ea22825db7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE6D65EA22825DB7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fe6d65ea22825db7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe6d65ea22825db7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe6d65ea22825db7)]
    fn reference_fe6d65ea22825db7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe6d65ea22825db7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fef7512987b367a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FEF7512987B367A3,
        GROUP_NAME,
        "count_pcre_a_z0_9_fef7512987b367a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fef7512987b367a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fef7512987b367a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fef7512987b367a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fef7512987b367a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fef7512987b367a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fef7512987b367a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fef7512987b367a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fef7512987b367a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_fef7512987b367a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fef7512987b367a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_fef7512987b367a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fef7512987b367a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fef7512987b367a3)]
    fn native_fef7512987b367a3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fef7512987b367a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fef7512987b367a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEF7512987B367A3,
        GROUP_NAME,
        "count_rust_a_z0_9_fef7512987b367a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fef7512987b367a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fef7512987b367a3)]
    fn rust_fef7512987b367a3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fef7512987b367a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fef7512987b367a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEF7512987B367A3,
        GROUP_NAME,
        "count_rust_a_z0_9_fef7512987b367a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fef7512987b367a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fef7512987b367a3)]
    fn reference_fef7512987b367a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fef7512987b367a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bc7d8895e2740b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BC7D8895E2740B5,
        GROUP_NAME,
        "count_pcre_0_9_wmy_4bc7d8895e2740b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bc7d8895e2740b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bc7d8895e2740b5)]
    fn native_4bc7d8895e2740b5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bc7d8895e2740b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bc7d8895e2740b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BC7D8895E2740B5,
        GROUP_NAME,
        "count_rust_0_9_wmy_4bc7d8895e2740b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bc7d8895e2740b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bc7d8895e2740b5)]
    fn rust_4bc7d8895e2740b5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bc7d8895e2740b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bc7d8895e2740b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BC7D8895E2740B5,
        GROUP_NAME,
        "count_rust_0_9_wmy_4bc7d8895e2740b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bc7d8895e2740b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bc7d8895e2740b5)]
    fn reference_4bc7d8895e2740b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bc7d8895e2740b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cda837fb20fb3308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDA837FB20FB3308,
        GROUP_NAME,
        "count_pcre_0_9_mg_cda837fb20fb3308"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::space_run(args = (8usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::alternating(args = (10usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cda837fb20fb3308)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cda837fb20fb3308)]
    fn native_cda837fb20fb3308(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cda837fb20fb3308"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cda837fb20fb3308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDA837FB20FB3308,
        GROUP_NAME,
        "count_rust_0_9_mg_cda837fb20fb3308"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cda837fb20fb3308)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cda837fb20fb3308)]
    fn rust_cda837fb20fb3308(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cda837fb20fb3308"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cda837fb20fb3308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDA837FB20FB3308,
        GROUP_NAME,
        "count_rust_0_9_mg_cda837fb20fb3308"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cda837fb20fb3308)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cda837fb20fb3308)]
    fn reference_cda837fb20fb3308(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cda837fb20fb3308"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9bf68dca8582037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9BF68DCA8582037,
        GROUP_NAME,
        "count_pcre_0_9_a_za_f9bf68dca8582037"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9bf68dca8582037)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9bf68dca8582037)]
    fn native_f9bf68dca8582037(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9bf68dca8582037"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9bf68dca8582037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9BF68DCA8582037,
        GROUP_NAME,
        "count_rust_0_9_a_za_f9bf68dca8582037"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9bf68dca8582037)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9bf68dca8582037)]
    fn rust_f9bf68dca8582037(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9bf68dca8582037"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9bf68dca8582037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9BF68DCA8582037,
        GROUP_NAME,
        "count_rust_0_9_a_za_f9bf68dca8582037"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9bf68dca8582037)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9bf68dca8582037)]
    fn reference_f9bf68dca8582037(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9bf68dca8582037"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cebe3f246f85230b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEBE3F246F85230B,
        GROUP_NAME,
        "count_pcre_0_9_0_9_cebe3f246f85230b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::space_run(args = (8usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::alternating(args = (10usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cebe3f246f85230b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cebe3f246f85230b)]
    fn native_cebe3f246f85230b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cebe3f246f85230b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cebe3f246f85230b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEBE3F246F85230B,
        GROUP_NAME,
        "count_rust_0_9_0_9_cebe3f246f85230b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cebe3f246f85230b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cebe3f246f85230b)]
    fn rust_cebe3f246f85230b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cebe3f246f85230b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cebe3f246f85230b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEBE3F246F85230B,
        GROUP_NAME,
        "count_rust_0_9_0_9_cebe3f246f85230b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cebe3f246f85230b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cebe3f246f85230b)]
    fn reference_cebe3f246f85230b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cebe3f246f85230b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8bd7b7fcc656689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8BD7B7FCC656689,
        GROUP_NAME,
        "count_pcre_0_9_a_z0_a8bd7b7fcc656689"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8bd7b7fcc656689)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8bd7b7fcc656689)]
    fn native_a8bd7b7fcc656689(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8bd7b7fcc656689"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8bd7b7fcc656689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8BD7B7FCC656689,
        GROUP_NAME,
        "count_rust_0_9_a_z0_a8bd7b7fcc656689"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8bd7b7fcc656689)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8bd7b7fcc656689)]
    fn rust_a8bd7b7fcc656689(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8bd7b7fcc656689"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8bd7b7fcc656689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8BD7B7FCC656689,
        GROUP_NAME,
        "count_rust_0_9_a_z0_a8bd7b7fcc656689"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8bd7b7fcc656689)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8bd7b7fcc656689)]
    fn reference_a8bd7b7fcc656689(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8bd7b7fcc656689"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf34fa67bb475110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF34FA67BB475110,
        GROUP_NAME,
        "count_pcre_a_z0_9_uid_cf34fa67bb475110"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf34fa67bb475110)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf34fa67bb475110)]
    fn native_cf34fa67bb475110(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf34fa67bb475110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf34fa67bb475110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF34FA67BB475110,
        GROUP_NAME,
        "count_rust_a_z0_9_uid_cf34fa67bb475110"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf34fa67bb475110)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf34fa67bb475110)]
    fn rust_cf34fa67bb475110(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf34fa67bb475110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf34fa67bb475110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF34FA67BB475110,
        GROUP_NAME,
        "count_rust_a_z0_9_uid_cf34fa67bb475110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf34fa67bb475110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf34fa67bb475110)]
    fn reference_cf34fa67bb475110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf34fa67bb475110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_941274795191529d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_941274795191529D, GROUP_NAME, "count_rust_a_z_941274795191529d")]
    #[bench::empty(args = (0usize), setup = setup_rust_941274795191529d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_941274795191529d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_941274795191529d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_941274795191529d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_941274795191529d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_941274795191529d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_941274795191529d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_941274795191529d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_941274795191529d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_941274795191529d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_941274795191529d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_941274795191529d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_941274795191529d)]
    fn rust_941274795191529d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_941274795191529d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_941274795191529d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_941274795191529D,
        GROUP_NAME,
        "count_rust_a_z_941274795191529d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_941274795191529d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_941274795191529d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_941274795191529d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_941274795191529d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_941274795191529d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_941274795191529d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_941274795191529d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_941274795191529d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_941274795191529d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_941274795191529d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_941274795191529d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_941274795191529d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_941274795191529d)]
    fn reference_941274795191529d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_941274795191529d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab2586c0a44f5018(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB2586C0A44F5018,
        GROUP_NAME,
        "count_rust_a_za_z_ab2586c0a44f5018"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab2586c0a44f5018)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab2586c0a44f5018)]
    fn rust_ab2586c0a44f5018(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab2586c0a44f5018"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab2586c0a44f5018(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB2586C0A44F5018,
        GROUP_NAME,
        "count_rust_a_za_z_ab2586c0a44f5018"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab2586c0a44f5018)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab2586c0a44f5018)]
    fn reference_ab2586c0a44f5018(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab2586c0a44f5018"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1869b741fd20d11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E1869B741FD20D11, GROUP_NAME, "count_rust_fhtps_e1869b741fd20d11")]
    #[bench::empty(args = (0usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1869b741fd20d11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1869b741fd20d11)]
    fn rust_e1869b741fd20d11(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1869b741fd20d11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1869b741fd20d11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1869B741FD20D11,
        GROUP_NAME,
        "count_rust_fhtps_e1869b741fd20d11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1869b741fd20d11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1869b741fd20d11)]
    fn reference_e1869b741fd20d11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1869b741fd20d11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa06c781149f34cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA06C781149F34CC,
        GROUP_NAME,
        "count_rust_a_z0_9_fa06c781149f34cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa06c781149f34cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa06c781149f34cc)]
    fn rust_fa06c781149f34cc(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa06c781149f34cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa06c781149f34cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA06C781149F34CC,
        GROUP_NAME,
        "count_rust_a_z0_9_fa06c781149f34cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa06c781149f34cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa06c781149f34cc)]
    fn reference_fa06c781149f34cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa06c781149f34cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_442d0c9b6dfa53ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_442D0C9B6DFA53AD,
        GROUP_NAME,
        "count_pcre_a_z_php_442d0c9b6dfa53ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_442d0c9b6dfa53ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_442d0c9b6dfa53ad)]
    fn native_442d0c9b6dfa53ad(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_442d0c9b6dfa53ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_442d0c9b6dfa53ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_442D0C9B6DFA53AD,
        GROUP_NAME,
        "count_rust_a_z_php_442d0c9b6dfa53ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_442d0c9b6dfa53ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_442d0c9b6dfa53ad)]
    fn rust_442d0c9b6dfa53ad(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_442d0c9b6dfa53ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_442d0c9b6dfa53ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_442D0C9B6DFA53AD,
        GROUP_NAME,
        "count_rust_a_z_php_442d0c9b6dfa53ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_442d0c9b6dfa53ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_442d0c9b6dfa53ad)]
    fn reference_442d0c9b6dfa53ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_442d0c9b6dfa53ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b227552092d2abbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B227552092D2ABBB,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_b227552092d2abbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b227552092d2abbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b227552092d2abbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b227552092d2abbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b227552092d2abbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b227552092d2abbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b227552092d2abbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b227552092d2abbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b227552092d2abbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b227552092d2abbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b227552092d2abbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b227552092d2abbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b227552092d2abbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b227552092d2abbb)]
    fn native_b227552092d2abbb(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b227552092d2abbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b227552092d2abbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B227552092D2ABBB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b227552092d2abbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b227552092d2abbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b227552092d2abbb)]
    fn rust_b227552092d2abbb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b227552092d2abbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b227552092d2abbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B227552092D2ABBB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b227552092d2abbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b227552092d2abbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b227552092d2abbb)]
    fn reference_b227552092d2abbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b227552092d2abbb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12ab09a412fc18a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12AB09A412FC18A7,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_12ab09a412fc18a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12ab09a412fc18a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12ab09a412fc18a7)]
    fn native_12ab09a412fc18a7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12ab09a412fc18a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12ab09a412fc18a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12AB09A412FC18A7,
        GROUP_NAME,
        "count_rust_a_z0_9_a_12ab09a412fc18a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12ab09a412fc18a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12ab09a412fc18a7)]
    fn rust_12ab09a412fc18a7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12ab09a412fc18a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12ab09a412fc18a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12AB09A412FC18A7,
        GROUP_NAME,
        "count_rust_a_z0_9_a_12ab09a412fc18a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12ab09a412fc18a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12ab09a412fc18a7)]
    fn reference_12ab09a412fc18a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12ab09a412fc18a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2122c56b8140c87a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2122C56B8140C87A,
        GROUP_NAME,
        "count_pcre_0_9_0_9_2122c56b8140c87a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2122c56b8140c87a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2122c56b8140c87a)]
    fn native_2122c56b8140c87a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2122c56b8140c87a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2122c56b8140c87a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2122C56B8140C87A,
        GROUP_NAME,
        "count_rust_0_9_0_9_2122c56b8140c87a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2122c56b8140c87a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2122c56b8140c87a)]
    fn rust_2122c56b8140c87a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2122c56b8140c87a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2122c56b8140c87a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2122C56B8140C87A,
        GROUP_NAME,
        "count_rust_0_9_0_9_2122c56b8140c87a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2122c56b8140c87a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2122c56b8140c87a)]
    fn reference_2122c56b8140c87a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2122c56b8140c87a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bbe32e79fc46de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BBE32E79FC46DE3,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_4bbe32e79fc46de3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bbe32e79fc46de3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bbe32e79fc46de3)]
    fn native_4bbe32e79fc46de3(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bbe32e79fc46de3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bbe32e79fc46de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BBE32E79FC46DE3,
        GROUP_NAME,
        "count_rust_a_z0_9_a_4bbe32e79fc46de3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bbe32e79fc46de3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bbe32e79fc46de3)]
    fn rust_4bbe32e79fc46de3(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bbe32e79fc46de3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bbe32e79fc46de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BBE32E79FC46DE3,
        GROUP_NAME,
        "count_rust_a_z0_9_a_4bbe32e79fc46de3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bbe32e79fc46de3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bbe32e79fc46de3)]
    fn reference_4bbe32e79fc46de3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bbe32e79fc46de3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8cf57315fdbb898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8CF57315FDBB898,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_a8cf57315fdbb898"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8cf57315fdbb898)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8cf57315fdbb898)]
    fn native_a8cf57315fdbb898(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8cf57315fdbb898"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8cf57315fdbb898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8CF57315FDBB898,
        GROUP_NAME,
        "count_rust_a_z0_9_a_a8cf57315fdbb898"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8cf57315fdbb898)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8cf57315fdbb898)]
    fn rust_a8cf57315fdbb898(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8cf57315fdbb898"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8cf57315fdbb898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8CF57315FDBB898,
        GROUP_NAME,
        "count_rust_a_z0_9_a_a8cf57315fdbb898"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8cf57315fdbb898)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8cf57315fdbb898)]
    fn reference_a8cf57315fdbb898(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8cf57315fdbb898"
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
                criterion::BenchmarkId::new(NATIVE_B25F057F749CB374.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b25f057f749cb374(regime);
                    bencher.iter(|| native_b25f057f749cb374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B25F057F749CB374.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b25f057f749cb374(regime);
                    bencher.iter(|| rust_b25f057f749cb374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B25F057F749CB374.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b25f057f749cb374(regime);
                    bencher.iter(|| reference_b25f057f749cb374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5462781E3594764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5462781e3594764(regime);
                    bencher.iter(|| native_b5462781e3594764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5462781E3594764.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5462781e3594764(regime);
                    bencher.iter(|| rust_b5462781e3594764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5462781E3594764.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5462781e3594764(regime);
                    bencher.iter(|| reference_b5462781e3594764(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B605B462D653C21A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b605b462d653c21a(regime);
                    bencher.iter(|| native_b605b462d653c21a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B605B462D653C21A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b605b462d653c21a(regime);
                    bencher.iter(|| rust_b605b462d653c21a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B605B462D653C21A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b605b462d653c21a(regime);
                    bencher.iter(|| reference_b605b462d653c21a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA81CAB5979404B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba81cab5979404b5(regime);
                    bencher.iter(|| native_ba81cab5979404b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA81CAB5979404B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba81cab5979404b5(regime);
                    bencher.iter(|| rust_ba81cab5979404b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA81CAB5979404B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba81cab5979404b5(regime);
                    bencher.iter(|| reference_ba81cab5979404b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAF03A02D10C9E29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baf03a02d10c9e29(regime);
                    bencher.iter(|| native_baf03a02d10c9e29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAF03A02D10C9E29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baf03a02d10c9e29(regime);
                    bencher.iter(|| rust_baf03a02d10c9e29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAF03A02D10C9E29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baf03a02d10c9e29(regime);
                    bencher.iter(|| reference_baf03a02d10c9e29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C22CD10A95280241.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c22cd10a95280241(regime);
                    bencher.iter(|| rust_c22cd10a95280241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C22CD10A95280241.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c22cd10a95280241(regime);
                    bencher.iter(|| reference_c22cd10a95280241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3ACA74CA04F8050.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3aca74ca04f8050(regime);
                    bencher.iter(|| native_c3aca74ca04f8050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3ACA74CA04F8050.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3aca74ca04f8050(regime);
                    bencher.iter(|| rust_c3aca74ca04f8050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3ACA74CA04F8050.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3aca74ca04f8050(regime);
                    bencher.iter(|| reference_c3aca74ca04f8050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7C4817D4AB09EE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7c4817d4ab09ee2(regime);
                    bencher.iter(|| native_c7c4817d4ab09ee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7C4817D4AB09EE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7c4817d4ab09ee2(regime);
                    bencher.iter(|| rust_c7c4817d4ab09ee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7C4817D4AB09EE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7c4817d4ab09ee2(regime);
                    bencher.iter(|| reference_c7c4817d4ab09ee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D56E2C36043AF61C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d56e2c36043af61c(regime);
                    bencher.iter(|| native_d56e2c36043af61c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D56E2C36043AF61C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d56e2c36043af61c(regime);
                    bencher.iter(|| rust_d56e2c36043af61c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D56E2C36043AF61C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d56e2c36043af61c(regime);
                    bencher.iter(|| reference_d56e2c36043af61c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9D77F87E172F676.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9d77f87e172f676(regime);
                    bencher.iter(|| rust_d9d77f87e172f676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9D77F87E172F676.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9d77f87e172f676(regime);
                    bencher.iter(|| reference_d9d77f87e172f676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD9503634BBD996A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd9503634bbd996a(regime);
                    bencher.iter(|| native_dd9503634bbd996a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD9503634BBD996A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd9503634bbd996a(regime);
                    bencher.iter(|| rust_dd9503634bbd996a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD9503634BBD996A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd9503634bbd996a(regime);
                    bencher.iter(|| reference_dd9503634bbd996a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1739F63A9F08A3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1739f63a9f08a3e(regime);
                    bencher.iter(|| rust_e1739f63a9f08a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1739F63A9F08A3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1739f63a9f08a3e(regime);
                    bencher.iter(|| reference_e1739f63a9f08a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC24C1483937758D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec24c1483937758d(regime);
                    bencher.iter(|| native_ec24c1483937758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC24C1483937758D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec24c1483937758d(regime);
                    bencher.iter(|| rust_ec24c1483937758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC24C1483937758D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec24c1483937758d(regime);
                    bencher.iter(|| reference_ec24c1483937758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9DC127AE26EB540.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9dc127ae26eb540(regime);
                    bencher.iter(|| native_f9dc127ae26eb540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9DC127AE26EB540.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9dc127ae26eb540(regime);
                    bencher.iter(|| rust_f9dc127ae26eb540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9DC127AE26EB540.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9dc127ae26eb540(regime);
                    bencher.iter(|| reference_f9dc127ae26eb540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE6D65EA22825DB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe6d65ea22825db7(regime);
                    bencher.iter(|| native_fe6d65ea22825db7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE6D65EA22825DB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe6d65ea22825db7(regime);
                    bencher.iter(|| rust_fe6d65ea22825db7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE6D65EA22825DB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe6d65ea22825db7(regime);
                    bencher.iter(|| reference_fe6d65ea22825db7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FEF7512987B367A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fef7512987b367a3(regime);
                    bencher.iter(|| native_fef7512987b367a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEF7512987B367A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fef7512987b367a3(regime);
                    bencher.iter(|| rust_fef7512987b367a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEF7512987B367A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fef7512987b367a3(regime);
                    bencher.iter(|| reference_fef7512987b367a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BC7D8895E2740B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bc7d8895e2740b5(regime);
                    bencher.iter(|| native_4bc7d8895e2740b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BC7D8895E2740B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bc7d8895e2740b5(regime);
                    bencher.iter(|| rust_4bc7d8895e2740b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BC7D8895E2740B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bc7d8895e2740b5(regime);
                    bencher.iter(|| reference_4bc7d8895e2740b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDA837FB20FB3308.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cda837fb20fb3308(regime);
                    bencher.iter(|| native_cda837fb20fb3308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDA837FB20FB3308.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cda837fb20fb3308(regime);
                    bencher.iter(|| rust_cda837fb20fb3308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDA837FB20FB3308.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cda837fb20fb3308(regime);
                    bencher.iter(|| reference_cda837fb20fb3308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9BF68DCA8582037.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9bf68dca8582037(regime);
                    bencher.iter(|| native_f9bf68dca8582037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9BF68DCA8582037.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9bf68dca8582037(regime);
                    bencher.iter(|| rust_f9bf68dca8582037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9BF68DCA8582037.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9bf68dca8582037(regime);
                    bencher.iter(|| reference_f9bf68dca8582037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEBE3F246F85230B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cebe3f246f85230b(regime);
                    bencher.iter(|| native_cebe3f246f85230b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEBE3F246F85230B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cebe3f246f85230b(regime);
                    bencher.iter(|| rust_cebe3f246f85230b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEBE3F246F85230B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cebe3f246f85230b(regime);
                    bencher.iter(|| reference_cebe3f246f85230b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8BD7B7FCC656689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8bd7b7fcc656689(regime);
                    bencher.iter(|| native_a8bd7b7fcc656689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8BD7B7FCC656689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8bd7b7fcc656689(regime);
                    bencher.iter(|| rust_a8bd7b7fcc656689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8BD7B7FCC656689.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8bd7b7fcc656689(regime);
                    bencher.iter(|| reference_a8bd7b7fcc656689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF34FA67BB475110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf34fa67bb475110(regime);
                    bencher.iter(|| native_cf34fa67bb475110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF34FA67BB475110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf34fa67bb475110(regime);
                    bencher.iter(|| rust_cf34fa67bb475110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF34FA67BB475110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf34fa67bb475110(regime);
                    bencher.iter(|| reference_cf34fa67bb475110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_941274795191529D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_941274795191529d(regime);
                    bencher.iter(|| rust_941274795191529d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_941274795191529D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_941274795191529d(regime);
                    bencher.iter(|| reference_941274795191529d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB2586C0A44F5018.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab2586c0a44f5018(regime);
                    bencher.iter(|| rust_ab2586c0a44f5018(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB2586C0A44F5018.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab2586c0a44f5018(regime);
                    bencher.iter(|| reference_ab2586c0a44f5018(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1869B741FD20D11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1869b741fd20d11(regime);
                    bencher.iter(|| rust_e1869b741fd20d11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1869B741FD20D11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1869b741fd20d11(regime);
                    bencher.iter(|| reference_e1869b741fd20d11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA06C781149F34CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa06c781149f34cc(regime);
                    bencher.iter(|| rust_fa06c781149f34cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA06C781149F34CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa06c781149f34cc(regime);
                    bencher.iter(|| reference_fa06c781149f34cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_442D0C9B6DFA53AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_442d0c9b6dfa53ad(regime);
                    bencher.iter(|| native_442d0c9b6dfa53ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_442D0C9B6DFA53AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_442d0c9b6dfa53ad(regime);
                    bencher.iter(|| rust_442d0c9b6dfa53ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_442D0C9B6DFA53AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_442d0c9b6dfa53ad(regime);
                    bencher.iter(|| reference_442d0c9b6dfa53ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B227552092D2ABBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b227552092d2abbb(regime);
                    bencher.iter(|| native_b227552092d2abbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B227552092D2ABBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b227552092d2abbb(regime);
                    bencher.iter(|| rust_b227552092d2abbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B227552092D2ABBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b227552092d2abbb(regime);
                    bencher.iter(|| reference_b227552092d2abbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12AB09A412FC18A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12ab09a412fc18a7(regime);
                    bencher.iter(|| native_12ab09a412fc18a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12AB09A412FC18A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12ab09a412fc18a7(regime);
                    bencher.iter(|| rust_12ab09a412fc18a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12AB09A412FC18A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12ab09a412fc18a7(regime);
                    bencher.iter(|| reference_12ab09a412fc18a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2122C56B8140C87A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2122c56b8140c87a(regime);
                    bencher.iter(|| native_2122c56b8140c87a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2122C56B8140C87A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2122c56b8140c87a(regime);
                    bencher.iter(|| rust_2122c56b8140c87a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2122C56B8140C87A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2122c56b8140c87a(regime);
                    bencher.iter(|| reference_2122c56b8140c87a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BBE32E79FC46DE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bbe32e79fc46de3(regime);
                    bencher.iter(|| native_4bbe32e79fc46de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BBE32E79FC46DE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bbe32e79fc46de3(regime);
                    bencher.iter(|| rust_4bbe32e79fc46de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BBE32E79FC46DE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bbe32e79fc46de3(regime);
                    bencher.iter(|| reference_4bbe32e79fc46de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8CF57315FDBB898.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8cf57315fdbb898(regime);
                    bencher.iter(|| native_a8cf57315fdbb898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8CF57315FDBB898.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8cf57315fdbb898(regime);
                    bencher.iter(|| rust_a8cf57315fdbb898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8CF57315FDBB898.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8cf57315fdbb898(regime);
                    bencher.iter(|| reference_a8cf57315fdbb898(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B25F057F749CB374 , RUST_B25F057F749CB374 , REFERENCE_B25F057F749CB374 , NATIVE_B5462781E3594764 , RUST_B5462781E3594764 , REFERENCE_B5462781E3594764 , NATIVE_B605B462D653C21A , RUST_B605B462D653C21A , REFERENCE_B605B462D653C21A , NATIVE_BA81CAB5979404B5 , RUST_BA81CAB5979404B5 , REFERENCE_BA81CAB5979404B5 , NATIVE_BAF03A02D10C9E29 , RUST_BAF03A02D10C9E29 , REFERENCE_BAF03A02D10C9E29 , RUST_C22CD10A95280241 , REFERENCE_C22CD10A95280241 , NATIVE_C3ACA74CA04F8050 , RUST_C3ACA74CA04F8050 , REFERENCE_C3ACA74CA04F8050 , NATIVE_C7C4817D4AB09EE2 , RUST_C7C4817D4AB09EE2 , REFERENCE_C7C4817D4AB09EE2 , NATIVE_D56E2C36043AF61C , RUST_D56E2C36043AF61C , REFERENCE_D56E2C36043AF61C , RUST_D9D77F87E172F676 , REFERENCE_D9D77F87E172F676 , NATIVE_DD9503634BBD996A , RUST_DD9503634BBD996A , REFERENCE_DD9503634BBD996A , RUST_E1739F63A9F08A3E , REFERENCE_E1739F63A9F08A3E , NATIVE_EC24C1483937758D , RUST_EC24C1483937758D , REFERENCE_EC24C1483937758D , NATIVE_F9DC127AE26EB540 , RUST_F9DC127AE26EB540 , REFERENCE_F9DC127AE26EB540 , NATIVE_FE6D65EA22825DB7 , RUST_FE6D65EA22825DB7 , REFERENCE_FE6D65EA22825DB7 , NATIVE_FEF7512987B367A3 , RUST_FEF7512987B367A3 , REFERENCE_FEF7512987B367A3 , NATIVE_4BC7D8895E2740B5 , RUST_4BC7D8895E2740B5 , REFERENCE_4BC7D8895E2740B5 , NATIVE_CDA837FB20FB3308 , RUST_CDA837FB20FB3308 , REFERENCE_CDA837FB20FB3308 , NATIVE_F9BF68DCA8582037 , RUST_F9BF68DCA8582037 , REFERENCE_F9BF68DCA8582037 , NATIVE_CEBE3F246F85230B , RUST_CEBE3F246F85230B , REFERENCE_CEBE3F246F85230B , NATIVE_A8BD7B7FCC656689 , RUST_A8BD7B7FCC656689 , REFERENCE_A8BD7B7FCC656689 , NATIVE_CF34FA67BB475110 , RUST_CF34FA67BB475110 , REFERENCE_CF34FA67BB475110 , RUST_941274795191529D , REFERENCE_941274795191529D , RUST_AB2586C0A44F5018 , REFERENCE_AB2586C0A44F5018 , RUST_E1869B741FD20D11 , REFERENCE_E1869B741FD20D11 , RUST_FA06C781149F34CC , REFERENCE_FA06C781149F34CC , NATIVE_442D0C9B6DFA53AD , RUST_442D0C9B6DFA53AD , REFERENCE_442D0C9B6DFA53AD , NATIVE_B227552092D2ABBB , RUST_B227552092D2ABBB , REFERENCE_B227552092D2ABBB , NATIVE_12AB09A412FC18A7 , RUST_12AB09A412FC18A7 , REFERENCE_12AB09A412FC18A7 , NATIVE_2122C56B8140C87A , RUST_2122C56B8140C87A , REFERENCE_2122C56B8140C87A , NATIVE_4BBE32E79FC46DE3 , RUST_4BBE32E79FC46DE3 , REFERENCE_4BBE32E79FC46DE3 , NATIVE_A8CF57315FDBB898 , RUST_A8CF57315FDBB898 , REFERENCE_A8CF57315FDBB898] , } , } ,);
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
