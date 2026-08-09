//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_008";
regexity::regex!(
    Native0,
    "^[_a-zA-Z0-9\\x{0600}-\\x{06FF}\\pL\\pS-]+$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^[_a-zA-Z0-9\\x{0600}-\\x{06FF}\\pL\\pS-]+$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\A[\\pL\\pM\\pN_-]+\\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\A[\\pL\\pM\\pN_-]+\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[~:#,$%&_=\\(\\)\\.\\? \\+\\-@\\/a-zA-Z0-9\\pL\\pS-]+$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^[~:#,$%&_=\\(\\)\\.\\? \\+\\-@\\/a-zA-Z0-9\\pL\\pS-]+$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(?:[\\x1f-\\x80])+$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(?:[\\x1f-\\x80])+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\A[\\pL\\pM]+\\z", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\A[\\pL\\pM]+\\z", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[^\\/?*:;{}\\\\\\n]+$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[^\\/?*:;{}\\\\\\n]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[\\p{L}0-9]+$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[\\p{L}0-9]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^[_a-zA-Z0-9\\x{0600}-\\x{06FF}\\(\\)\\.{}:\\/\\pL\\pS-]+$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^[_a-zA-Z0-9\\x{0600}-\\x{06FF}\\(\\)\\.{}:\\/\\pL\\pS-]+$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[\\s$#%.,:+\\-*\\/_a-zA-Z0-9-]+$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[\\s$#%.,:+\\-*\\/_a-zA-Z0-9-]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[\\@0-9a-z\\.\\s_\\-\\/]+$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[\\@0-9a-z\\.\\s_\\-\\/]+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[^\\/\\\\<>:\"|?*]+$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[^\\/\\\\<>:\"|?*]+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-z0-9\\_\\s\\-\\.\\/]+$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-z0-9\\_\\s\\-\\.\\/]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\A[\\pL\\pM\\pN]+\\z", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\A[\\pL\\pM\\pN]+\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\d+[0-9.]+$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\d+[0-9.]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\d+\\s+(\\d+)$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\d+\\s+(\\d+)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\d+\\s{2,}.+\\s{2,}[^\\s]+$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\d+\\s{2,}.+\\s{2,}[^\\s]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\w+\\s+\\w+:\\/\\/\\S+\\s+.*?[\\r\\n].*?Host:[ \\t]+[\\w\\.:]+\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^\\w+\\s+\\w+:\\/\\/\\S+\\s+.*?[\\r\\n].*?Host:[ \\t]+[\\w\\.:]+\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[\\d]+ killed with ([0-9]+?)\\n(.*?)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[\\d]+ killed with ([0-9]+?)\\n(.*?)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^.+\\(line ([0-9]+)\\):(.+)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^.+\\(line ([0-9]+)\\):(.+)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[^\\.]+\\.(\\d+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[^\\.]+\\.(\\d+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[^:]+:([^=]+)=\"(.+)\"$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[^:]+:([^=]+)=\"(.+)\"$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[^(]+\\((.*)\\).*$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[^(]+\\((.*)\\).*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^.+<\\/\\@LICENSE>", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^.+<\\/\\@LICENSE>", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\A.+assets/javascripts/", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\A.+assets/javascripts/", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[\\w-]+\\.\\*$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[\\w-]+\\.\\*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\d+\\.[0-9.]+$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\d+\\.[0-9.]+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\A[\\w.-]+/[\\w.-]+\\z", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\A[\\w.-]+/[\\w.-]+\\z", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[^:]+::[^:]+$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[^:]+::[^:]+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\A[^@]+@[^@]+\\z", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\A[^@]+@[^@]+\\z", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\A[^@\\s]+@[^@\\s]+\\z", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\A[^@\\s]+@[^@\\s]+\\z", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[^:=\"]+:[^:=\"]+$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[^:=\"]+:[^:=\"]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\A[^\\/]+ \\([\\w.]+\\) ", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\A[^\\/]+ \\([\\w.]+\\) ", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11417usize,
        id: "1bb6f8c69359de2e",
        pattern: "^[_a-zA-Z0-9\\x{0600}-\\x{06FF}\\pL\\pS-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 7119usize,
        id: "1e76127fb970019c",
        pattern: "\\A[\\pL\\pM\\pN_-]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 11686usize,
        id: "435bf68de0c1fe0f",
        pattern: "^[~:#,$%&_=\\(\\)\\.\\? \\+\\-@\\/a-zA-Z0-9\\pL\\pS-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 9147usize,
        id: "4ea634807e9f0c72",
        pattern: "^(?:[\\x1f-\\x80])+$",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Suricon2018/Detect_Malicious_Communications_Even_Under_TLS.rules",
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
        index: 7120usize,
        id: "5f13fb84b10c827a",
        pattern: "\\A[\\pL\\pM]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 11376usize,
        id: "6b9c38484d8a5763",
        pattern: "^[^\\/?*:;{}\\\\\\n]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/User/DataUser/User.php",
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
        index: 11259usize,
        id: "76a81bb99f968312",
        pattern: "^[\\p{L}0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Elasticsearch/Admin/AdminSearcher.php",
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
        index: 11416usize,
        id: "a16222582ea95fba",
        pattern: "^[_a-zA-Z0-9\\x{0600}-\\x{06FF}\\(\\)\\.{}:\\/\\pL\\pS-]+$",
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
        index: 11266usize,
        id: "a2933744dc68585a",
        pattern: "^[\\s$#%.,:+\\-*\\/_a-zA-Z0-9-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Theme/ThemeConfigValueAccessor.php",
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
        index: 11240usize,
        id: "b07fe7d434a4bd2e",
        pattern: "^[\\@0-9a-z\\.\\s_\\-\\/]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/editor/traits/FileSystemFunctions.php",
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
        index: 11378usize,
        id: "c6d798520f48247c",
        pattern: "^[^\\/\\\\<>:\"|?*]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/media/widgets/MediaManager.php",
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
        index: 11452usize,
        id: "dcac3b22b44d0460",
        pattern: "^[a-z0-9\\_\\s\\-\\.\\/]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/helpers/File.php",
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
        index: 7118usize,
        id: "fbb0622238391040",
        pattern: "\\A[\\pL\\pM\\pN]+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 11969usize,
        id: "1cbbf89c577f18e1",
        pattern: "^\\d+[0-9.]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_sendmail.php",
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
        index: 11985usize,
        id: "b42b717191df6378",
        pattern: "^\\d+\\s+(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Console/Command/HelpCommand.php",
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
        index: 11987usize,
        id: "b47d201ca81692eb",
        pattern: "^\\d+\\s{2,}.+\\s{2,}[^\\s]+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane_core/lib/fastlane_core/itunes_transporter.rb",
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
        index: 12313usize,
        id: "2100acaed140b270",
        pattern: "^\\w+\\s+\\w+:\\/\\/\\S+\\s+.*?[\\r\\n].*?Host:[ \\t]+[\\w\\.:]+\\b",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Squid 3.5 http cache poisoning/squid.rules",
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
        index: 11250usize,
        id: "fea4711fc60bd476",
        pattern: "^[\\d]+ killed with ([0-9]+?)\\n(.*?)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/IPC/Cmd.pm",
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
        index: 10407usize,
        id: "dfcfc69a3859ba9b",
        pattern: "^.+\\(line ([0-9]+)\\):(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Zend/Sniffs/Debug/CodeAnalyzerSniff.php",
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
        index: 11375usize,
        id: "83b842c59f8bfff0",
        pattern: "^[^\\.]+\\.(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/bsml_sax.pm",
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
        index: 11364usize,
        id: "d8b0226b7b70c4f0",
        pattern: "^[^:]+:([^=]+)=\"(.+)\"$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/View/Themed/Overmind/Elements/genericElementsBS5/IndexTable/Fields/galaxy.ctp",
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
        index: 11333usize,
        id: "0838ae257036ad98",
        pattern: "^[^(]+\\((.*)\\).*$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/cubrid/QueryBuilder.php",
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
        index: 10405usize,
        id: "10914b6c97b9cb94",
        pattern: "^.+<\\/\\@LICENSE>",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/replace_license_blocks",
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
        index: 7063usize,
        id: "8a6bbc4618210c00",
        pattern: "\\A.+assets/javascripts/",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/pretty_text.rb",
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
        index: 11291usize,
        id: "d690cab46ff25906",
        pattern: "^[\\w-]+\\.\\*$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/IdentifierQuoter.php",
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
        index: 11970usize,
        id: "1fb911fedcefa597",
        pattern: "^\\d+\\.[0-9.]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_sendmail.php",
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
        index: 7122usize,
        id: "0bc1c12f635590fb",
        pattern: "\\A[\\w.-]+/[\\w.-]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/plugins/discourse-github/app/models/github_repo.rb",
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
        index: 11365usize,
        id: "38065e57e3369b91",
        pattern: "^[^:]+::[^:]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Config/FileFilter.php",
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
        index: 7132usize,
        id: "3e4fe87f00b3a8d0",
        pattern: "\\A[^@]+@[^@]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/config/initializers/devise.rb",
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
        index: 7131usize,
        id: "4cfc57dd6af9ac24",
        pattern: "\\A[^@\\s]+@[^@\\s]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/heartcombo/devise/blob/372b295fe6f63b4af3269f5dcd51a18c0bc2016c/lib/devise.rb",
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
        index: 11360usize,
        id: "91eeb05f8d54095f",
        pattern: "^[^:=\"]+:[^:=\"]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/DecayingModelsFormulas/Base.php",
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
        index: 7136usize,
        id: "5a1e86eb7706069d",
        pattern: "\\A[^\\/]+ \\([\\w.]+\\) ",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/backtrace_cleaner.rb",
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
    fn setup_native_1bb6f8c69359de2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BB6F8C69359DE2E,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_1bb6f8c69359de2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bb6f8c69359de2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bb6f8c69359de2e)]
    fn native_1bb6f8c69359de2e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bb6f8c69359de2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bb6f8c69359de2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BB6F8C69359DE2E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1bb6f8c69359de2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bb6f8c69359de2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bb6f8c69359de2e)]
    fn rust_1bb6f8c69359de2e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bb6f8c69359de2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bb6f8c69359de2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BB6F8C69359DE2E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1bb6f8c69359de2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bb6f8c69359de2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bb6f8c69359de2e)]
    fn reference_1bb6f8c69359de2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bb6f8c69359de2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e76127fb970019c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E76127FB970019C,
        GROUP_NAME,
        "count_rust_a_pl_pm_pn_1e76127fb970019c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e76127fb970019c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e76127fb970019c)]
    fn rust_1e76127fb970019c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e76127fb970019c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e76127fb970019c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E76127FB970019C,
        GROUP_NAME,
        "count_rust_a_pl_pm_pn_1e76127fb970019c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e76127fb970019c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e76127fb970019c)]
    fn reference_1e76127fb970019c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e76127fb970019c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_435bf68de0c1fe0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_435BF68DE0C1FE0F,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_435bf68de0c1fe0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_435bf68de0c1fe0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_435bf68de0c1fe0f)]
    fn native_435bf68de0c1fe0f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_435bf68de0c1fe0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_435bf68de0c1fe0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_435BF68DE0C1FE0F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_435bf68de0c1fe0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_435bf68de0c1fe0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_435bf68de0c1fe0f)]
    fn rust_435bf68de0c1fe0f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_435bf68de0c1fe0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_435bf68de0c1fe0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_435BF68DE0C1FE0F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_435bf68de0c1fe0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_435bf68de0c1fe0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_435bf68de0c1fe0f)]
    fn reference_435bf68de0c1fe0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_435bf68de0c1fe0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ea634807e9f0c72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4EA634807E9F0C72,
        GROUP_NAME,
        "count_pcre_x1f_x80_4ea634807e9f0c72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ea634807e9f0c72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ea634807e9f0c72)]
    fn native_4ea634807e9f0c72(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ea634807e9f0c72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ea634807e9f0c72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EA634807E9F0C72,
        GROUP_NAME,
        "count_rust_x1f_x80_4ea634807e9f0c72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ea634807e9f0c72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ea634807e9f0c72)]
    fn rust_4ea634807e9f0c72(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ea634807e9f0c72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ea634807e9f0c72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EA634807E9F0C72,
        GROUP_NAME,
        "count_rust_x1f_x80_4ea634807e9f0c72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ea634807e9f0c72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ea634807e9f0c72)]
    fn reference_4ea634807e9f0c72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ea634807e9f0c72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f13fb84b10c827a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F13FB84B10C827A,
        GROUP_NAME,
        "count_rust_a_pl_pm_z_5f13fb84b10c827a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f13fb84b10c827a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f13fb84b10c827a)]
    fn rust_5f13fb84b10c827a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f13fb84b10c827a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f13fb84b10c827a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F13FB84B10C827A,
        GROUP_NAME,
        "count_rust_a_pl_pm_z_5f13fb84b10c827a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f13fb84b10c827a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f13fb84b10c827a)]
    fn reference_5f13fb84b10c827a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f13fb84b10c827a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b9c38484d8a5763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6B9C38484D8A5763, GROUP_NAME, "count_pcre_n_6b9c38484d8a5763")]
    #[bench::empty(args = (0usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b9c38484d8a5763)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b9c38484d8a5763)]
    fn native_6b9c38484d8a5763(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b9c38484d8a5763"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b9c38484d8a5763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6B9C38484D8A5763, GROUP_NAME, "count_rust_n_6b9c38484d8a5763")]
    #[bench::empty(args = (0usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b9c38484d8a5763)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b9c38484d8a5763)]
    fn rust_6b9c38484d8a5763(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b9c38484d8a5763"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b9c38484d8a5763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B9C38484D8A5763,
        GROUP_NAME,
        "count_rust_n_6b9c38484d8a5763"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b9c38484d8a5763)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b9c38484d8a5763)]
    fn reference_6b9c38484d8a5763(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b9c38484d8a5763"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76a81bb99f968312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76A81BB99F968312,
        GROUP_NAME,
        "count_pcre_p_l_0_9_76a81bb99f968312"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76a81bb99f968312)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76a81bb99f968312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76a81bb99f968312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76a81bb99f968312)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76a81bb99f968312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76a81bb99f968312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76a81bb99f968312)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76a81bb99f968312)]
    #[bench::space_run(args = (8usize), setup = setup_native_76a81bb99f968312)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76a81bb99f968312)]
    #[bench::alternating(args = (10usize), setup = setup_native_76a81bb99f968312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76a81bb99f968312)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76a81bb99f968312)]
    fn native_76a81bb99f968312(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76a81bb99f968312"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76a81bb99f968312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76A81BB99F968312,
        GROUP_NAME,
        "count_rust_p_l_0_9_76a81bb99f968312"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76a81bb99f968312)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76a81bb99f968312)]
    fn rust_76a81bb99f968312(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76a81bb99f968312"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76a81bb99f968312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76A81BB99F968312,
        GROUP_NAME,
        "count_rust_p_l_0_9_76a81bb99f968312"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76a81bb99f968312)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76a81bb99f968312)]
    fn reference_76a81bb99f968312(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76a81bb99f968312"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a16222582ea95fba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A16222582EA95FBA,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_a16222582ea95fba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a16222582ea95fba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a16222582ea95fba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a16222582ea95fba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a16222582ea95fba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a16222582ea95fba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a16222582ea95fba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a16222582ea95fba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a16222582ea95fba)]
    #[bench::space_run(args = (8usize), setup = setup_native_a16222582ea95fba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a16222582ea95fba)]
    #[bench::alternating(args = (10usize), setup = setup_native_a16222582ea95fba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a16222582ea95fba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a16222582ea95fba)]
    fn native_a16222582ea95fba(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a16222582ea95fba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a16222582ea95fba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A16222582EA95FBA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a16222582ea95fba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a16222582ea95fba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a16222582ea95fba)]
    fn rust_a16222582ea95fba(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a16222582ea95fba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a16222582ea95fba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A16222582EA95FBA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a16222582ea95fba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a16222582ea95fba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a16222582ea95fba)]
    fn reference_a16222582ea95fba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a16222582ea95fba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2933744dc68585a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2933744DC68585A,
        GROUP_NAME,
        "count_pcre_s_a_za_z0_a2933744dc68585a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2933744dc68585a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2933744dc68585a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2933744dc68585a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2933744dc68585a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2933744dc68585a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2933744dc68585a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2933744dc68585a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2933744dc68585a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2933744dc68585a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2933744dc68585a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2933744dc68585a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2933744dc68585a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2933744dc68585a)]
    fn native_a2933744dc68585a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2933744dc68585a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2933744dc68585a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2933744DC68585A,
        GROUP_NAME,
        "count_rust_s_a_za_z0_a2933744dc68585a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2933744dc68585a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2933744dc68585a)]
    fn rust_a2933744dc68585a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2933744dc68585a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2933744dc68585a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2933744DC68585A,
        GROUP_NAME,
        "count_rust_s_a_za_z0_a2933744dc68585a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2933744dc68585a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2933744dc68585a)]
    fn reference_a2933744dc68585a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2933744dc68585a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b07fe7d434a4bd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B07FE7D434A4BD2E,
        GROUP_NAME,
        "count_pcre_0_9a_z_s_b07fe7d434a4bd2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b07fe7d434a4bd2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b07fe7d434a4bd2e)]
    fn native_b07fe7d434a4bd2e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b07fe7d434a4bd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b07fe7d434a4bd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B07FE7D434A4BD2E,
        GROUP_NAME,
        "count_rust_0_9a_z_s_b07fe7d434a4bd2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b07fe7d434a4bd2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b07fe7d434a4bd2e)]
    fn rust_b07fe7d434a4bd2e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b07fe7d434a4bd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b07fe7d434a4bd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B07FE7D434A4BD2E,
        GROUP_NAME,
        "count_rust_0_9a_z_s_b07fe7d434a4bd2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b07fe7d434a4bd2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b07fe7d434a4bd2e)]
    fn reference_b07fe7d434a4bd2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b07fe7d434a4bd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6d798520f48247c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6D798520F48247C,
        GROUP_NAME,
        "count_pcre_pattern_c6d798520f48247c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6d798520f48247c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6d798520f48247c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6d798520f48247c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6d798520f48247c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6d798520f48247c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6d798520f48247c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6d798520f48247c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6d798520f48247c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6d798520f48247c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6d798520f48247c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6d798520f48247c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6d798520f48247c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6d798520f48247c)]
    fn native_c6d798520f48247c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6d798520f48247c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d798520f48247c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6D798520F48247C,
        GROUP_NAME,
        "count_rust_pattern_c6d798520f48247c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d798520f48247c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d798520f48247c)]
    fn rust_c6d798520f48247c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d798520f48247c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d798520f48247c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D798520F48247C,
        GROUP_NAME,
        "count_rust_pattern_c6d798520f48247c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d798520f48247c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d798520f48247c)]
    fn reference_c6d798520f48247c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d798520f48247c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcac3b22b44d0460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCAC3B22B44D0460,
        GROUP_NAME,
        "count_pcre_a_z0_9_s_dcac3b22b44d0460"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcac3b22b44d0460)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcac3b22b44d0460)]
    fn native_dcac3b22b44d0460(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcac3b22b44d0460"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcac3b22b44d0460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCAC3B22B44D0460,
        GROUP_NAME,
        "count_rust_a_z0_9_s_dcac3b22b44d0460"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcac3b22b44d0460)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcac3b22b44d0460)]
    fn rust_dcac3b22b44d0460(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcac3b22b44d0460"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcac3b22b44d0460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCAC3B22B44D0460,
        GROUP_NAME,
        "count_rust_a_z0_9_s_dcac3b22b44d0460"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcac3b22b44d0460)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcac3b22b44d0460)]
    fn reference_dcac3b22b44d0460(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcac3b22b44d0460"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbb0622238391040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBB0622238391040,
        GROUP_NAME,
        "count_rust_a_pl_pm_pn_fbb0622238391040"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbb0622238391040)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbb0622238391040)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbb0622238391040)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbb0622238391040)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbb0622238391040)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbb0622238391040)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbb0622238391040)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbb0622238391040)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbb0622238391040)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbb0622238391040)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbb0622238391040)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbb0622238391040)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbb0622238391040)]
    fn rust_fbb0622238391040(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbb0622238391040"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbb0622238391040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBB0622238391040,
        GROUP_NAME,
        "count_rust_a_pl_pm_pn_fbb0622238391040"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbb0622238391040)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbb0622238391040)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbb0622238391040)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbb0622238391040)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbb0622238391040)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbb0622238391040)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbb0622238391040)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbb0622238391040)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbb0622238391040)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbb0622238391040)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbb0622238391040)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbb0622238391040)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbb0622238391040)]
    fn reference_fbb0622238391040(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbb0622238391040"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1cbbf89c577f18e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CBBF89C577F18E1,
        GROUP_NAME,
        "count_pcre_d_0_9_1cbbf89c577f18e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1cbbf89c577f18e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1cbbf89c577f18e1)]
    fn native_1cbbf89c577f18e1(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1cbbf89c577f18e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cbbf89c577f18e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1CBBF89C577F18E1, GROUP_NAME, "count_rust_d_0_9_1cbbf89c577f18e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cbbf89c577f18e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cbbf89c577f18e1)]
    fn rust_1cbbf89c577f18e1(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cbbf89c577f18e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cbbf89c577f18e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CBBF89C577F18E1,
        GROUP_NAME,
        "count_rust_d_0_9_1cbbf89c577f18e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cbbf89c577f18e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cbbf89c577f18e1)]
    fn reference_1cbbf89c577f18e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cbbf89c577f18e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b42b717191df6378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B42B717191DF6378,
        GROUP_NAME,
        "count_pcre_d_s_d_b42b717191df6378"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b42b717191df6378)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b42b717191df6378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b42b717191df6378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b42b717191df6378)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b42b717191df6378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b42b717191df6378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b42b717191df6378)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b42b717191df6378)]
    #[bench::space_run(args = (8usize), setup = setup_native_b42b717191df6378)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b42b717191df6378)]
    #[bench::alternating(args = (10usize), setup = setup_native_b42b717191df6378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b42b717191df6378)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b42b717191df6378)]
    fn native_b42b717191df6378(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b42b717191df6378"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42b717191df6378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B42B717191DF6378, GROUP_NAME, "count_rust_d_s_d_b42b717191df6378")]
    #[bench::empty(args = (0usize), setup = setup_rust_b42b717191df6378)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42b717191df6378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42b717191df6378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42b717191df6378)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42b717191df6378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42b717191df6378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42b717191df6378)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42b717191df6378)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42b717191df6378)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42b717191df6378)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42b717191df6378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42b717191df6378)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42b717191df6378)]
    fn rust_b42b717191df6378(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42b717191df6378"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42b717191df6378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42B717191DF6378,
        GROUP_NAME,
        "count_rust_d_s_d_b42b717191df6378"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42b717191df6378)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42b717191df6378)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42b717191df6378)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42b717191df6378)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42b717191df6378)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42b717191df6378)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42b717191df6378)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42b717191df6378)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42b717191df6378)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42b717191df6378)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42b717191df6378)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42b717191df6378)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42b717191df6378)]
    fn reference_b42b717191df6378(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42b717191df6378"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b47d201ca81692eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B47D201CA81692EB,
        GROUP_NAME,
        "count_pcre_d_s_2_s_b47d201ca81692eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b47d201ca81692eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b47d201ca81692eb)]
    fn native_b47d201ca81692eb(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b47d201ca81692eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b47d201ca81692eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B47D201CA81692EB,
        GROUP_NAME,
        "count_rust_d_s_2_s_b47d201ca81692eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b47d201ca81692eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b47d201ca81692eb)]
    fn rust_b47d201ca81692eb(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b47d201ca81692eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b47d201ca81692eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B47D201CA81692EB,
        GROUP_NAME,
        "count_rust_d_s_2_s_b47d201ca81692eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b47d201ca81692eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b47d201ca81692eb)]
    fn reference_b47d201ca81692eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b47d201ca81692eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2100acaed140b270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2100ACAED140B270,
        GROUP_NAME,
        "count_rust_w_s_w_s_2100acaed140b270"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2100acaed140b270)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2100acaed140b270)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2100acaed140b270)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2100acaed140b270)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2100acaed140b270)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2100acaed140b270)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2100acaed140b270)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2100acaed140b270)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2100acaed140b270)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2100acaed140b270)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2100acaed140b270)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2100acaed140b270)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2100acaed140b270)]
    fn rust_2100acaed140b270(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2100acaed140b270"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2100acaed140b270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2100ACAED140B270,
        GROUP_NAME,
        "count_rust_w_s_w_s_2100acaed140b270"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2100acaed140b270)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2100acaed140b270)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2100acaed140b270)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2100acaed140b270)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2100acaed140b270)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2100acaed140b270)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2100acaed140b270)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2100acaed140b270)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2100acaed140b270)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2100acaed140b270)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2100acaed140b270)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2100acaed140b270)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2100acaed140b270)]
    fn reference_2100acaed140b270(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2100acaed140b270"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fea4711fc60bd476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FEA4711FC60BD476,
        GROUP_NAME,
        "count_pcre_d_killed_with_0_fea4711fc60bd476"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::space_run(args = (8usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::alternating(args = (10usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fea4711fc60bd476)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fea4711fc60bd476)]
    fn native_fea4711fc60bd476(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fea4711fc60bd476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fea4711fc60bd476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEA4711FC60BD476,
        GROUP_NAME,
        "count_rust_d_killed_with_0_fea4711fc60bd476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fea4711fc60bd476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fea4711fc60bd476)]
    fn rust_fea4711fc60bd476(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fea4711fc60bd476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fea4711fc60bd476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEA4711FC60BD476,
        GROUP_NAME,
        "count_rust_d_killed_with_0_fea4711fc60bd476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fea4711fc60bd476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fea4711fc60bd476)]
    fn reference_fea4711fc60bd476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fea4711fc60bd476"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfcfc69a3859ba9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFCFC69A3859BA9B,
        GROUP_NAME,
        "count_pcre_line_0_9_dfcfc69a3859ba9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfcfc69a3859ba9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfcfc69a3859ba9b)]
    fn native_dfcfc69a3859ba9b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfcfc69a3859ba9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfcfc69a3859ba9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFCFC69A3859BA9B,
        GROUP_NAME,
        "count_rust_line_0_9_dfcfc69a3859ba9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfcfc69a3859ba9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfcfc69a3859ba9b)]
    fn rust_dfcfc69a3859ba9b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfcfc69a3859ba9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfcfc69a3859ba9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFCFC69A3859BA9B,
        GROUP_NAME,
        "count_rust_line_0_9_dfcfc69a3859ba9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfcfc69a3859ba9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfcfc69a3859ba9b)]
    fn reference_dfcfc69a3859ba9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfcfc69a3859ba9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83b842c59f8bfff0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_83B842C59F8BFFF0, GROUP_NAME, "count_pcre_d_83b842c59f8bfff0")]
    #[bench::empty(args = (0usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::space_run(args = (8usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::alternating(args = (10usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83b842c59f8bfff0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83b842c59f8bfff0)]
    fn native_83b842c59f8bfff0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83b842c59f8bfff0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83b842c59f8bfff0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_83B842C59F8BFFF0, GROUP_NAME, "count_rust_d_83b842c59f8bfff0")]
    #[bench::empty(args = (0usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83b842c59f8bfff0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83b842c59f8bfff0)]
    fn rust_83b842c59f8bfff0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83b842c59f8bfff0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83b842c59f8bfff0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83B842C59F8BFFF0,
        GROUP_NAME,
        "count_rust_d_83b842c59f8bfff0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83b842c59f8bfff0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83b842c59f8bfff0)]
    fn reference_83b842c59f8bfff0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83b842c59f8bfff0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8b0226b7b70c4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8B0226B7B70C4F0,
        GROUP_NAME,
        "count_pcre_pattern_d8b0226b7b70c4f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8b0226b7b70c4f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8b0226b7b70c4f0)]
    fn native_d8b0226b7b70c4f0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8b0226b7b70c4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8b0226b7b70c4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8B0226B7B70C4F0,
        GROUP_NAME,
        "count_rust_pattern_d8b0226b7b70c4f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8b0226b7b70c4f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8b0226b7b70c4f0)]
    fn rust_d8b0226b7b70c4f0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8b0226b7b70c4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8b0226b7b70c4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8B0226B7B70C4F0,
        GROUP_NAME,
        "count_rust_pattern_d8b0226b7b70c4f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8b0226b7b70c4f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8b0226b7b70c4f0)]
    fn reference_d8b0226b7b70c4f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8b0226b7b70c4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0838ae257036ad98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0838AE257036AD98,
        GROUP_NAME,
        "count_pcre_pattern_0838ae257036ad98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0838ae257036ad98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0838ae257036ad98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0838ae257036ad98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0838ae257036ad98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0838ae257036ad98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0838ae257036ad98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0838ae257036ad98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0838ae257036ad98)]
    #[bench::space_run(args = (8usize), setup = setup_native_0838ae257036ad98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0838ae257036ad98)]
    #[bench::alternating(args = (10usize), setup = setup_native_0838ae257036ad98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0838ae257036ad98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0838ae257036ad98)]
    fn native_0838ae257036ad98(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0838ae257036ad98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0838ae257036ad98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0838AE257036AD98,
        GROUP_NAME,
        "count_rust_pattern_0838ae257036ad98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0838ae257036ad98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0838ae257036ad98)]
    fn rust_0838ae257036ad98(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0838ae257036ad98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0838ae257036ad98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0838AE257036AD98,
        GROUP_NAME,
        "count_rust_pattern_0838ae257036ad98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0838ae257036ad98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0838ae257036ad98)]
    fn reference_0838ae257036ad98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0838ae257036ad98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10914b6c97b9cb94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10914B6C97B9CB94,
        GROUP_NAME,
        "count_rust_license_10914b6c97b9cb94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10914b6c97b9cb94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10914b6c97b9cb94)]
    fn rust_10914b6c97b9cb94(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10914b6c97b9cb94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10914b6c97b9cb94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10914B6C97B9CB94,
        GROUP_NAME,
        "count_rust_license_10914b6c97b9cb94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10914b6c97b9cb94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10914b6c97b9cb94)]
    fn reference_10914b6c97b9cb94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10914b6c97b9cb94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a6bbc4618210c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A6BBC4618210C00,
        GROUP_NAME,
        "count_rust_a_assets_javascripts_8a6bbc4618210c00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a6bbc4618210c00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a6bbc4618210c00)]
    fn rust_8a6bbc4618210c00(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a6bbc4618210c00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a6bbc4618210c00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A6BBC4618210C00,
        GROUP_NAME,
        "count_rust_a_assets_javascripts_8a6bbc4618210c00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a6bbc4618210c00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a6bbc4618210c00)]
    fn reference_8a6bbc4618210c00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a6bbc4618210c00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d690cab46ff25906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D690CAB46FF25906, GROUP_NAME, "count_pcre_w_d690cab46ff25906")]
    #[bench::empty(args = (0usize), setup = setup_native_d690cab46ff25906)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d690cab46ff25906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d690cab46ff25906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d690cab46ff25906)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d690cab46ff25906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d690cab46ff25906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d690cab46ff25906)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d690cab46ff25906)]
    #[bench::space_run(args = (8usize), setup = setup_native_d690cab46ff25906)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d690cab46ff25906)]
    #[bench::alternating(args = (10usize), setup = setup_native_d690cab46ff25906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d690cab46ff25906)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d690cab46ff25906)]
    fn native_d690cab46ff25906(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d690cab46ff25906"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d690cab46ff25906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D690CAB46FF25906, GROUP_NAME, "count_rust_w_d690cab46ff25906")]
    #[bench::empty(args = (0usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d690cab46ff25906)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d690cab46ff25906)]
    fn rust_d690cab46ff25906(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d690cab46ff25906"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d690cab46ff25906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D690CAB46FF25906,
        GROUP_NAME,
        "count_rust_w_d690cab46ff25906"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d690cab46ff25906)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d690cab46ff25906)]
    fn reference_d690cab46ff25906(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d690cab46ff25906"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1fb911fedcefa597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1FB911FEDCEFA597,
        GROUP_NAME,
        "count_pcre_d_0_9_1fb911fedcefa597"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::space_run(args = (8usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::alternating(args = (10usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1fb911fedcefa597)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1fb911fedcefa597)]
    fn native_1fb911fedcefa597(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1fb911fedcefa597"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fb911fedcefa597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1FB911FEDCEFA597, GROUP_NAME, "count_rust_d_0_9_1fb911fedcefa597")]
    #[bench::empty(args = (0usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fb911fedcefa597)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fb911fedcefa597)]
    fn rust_1fb911fedcefa597(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fb911fedcefa597"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fb911fedcefa597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FB911FEDCEFA597,
        GROUP_NAME,
        "count_rust_d_0_9_1fb911fedcefa597"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fb911fedcefa597)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fb911fedcefa597)]
    fn reference_1fb911fedcefa597(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fb911fedcefa597"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bc1c12f635590fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BC1C12F635590FB,
        GROUP_NAME,
        "count_rust_a_w_w_z_0bc1c12f635590fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bc1c12f635590fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bc1c12f635590fb)]
    fn rust_0bc1c12f635590fb(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bc1c12f635590fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bc1c12f635590fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BC1C12F635590FB,
        GROUP_NAME,
        "count_rust_a_w_w_z_0bc1c12f635590fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bc1c12f635590fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bc1c12f635590fb)]
    fn reference_0bc1c12f635590fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bc1c12f635590fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38065e57e3369b91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38065E57E3369B91,
        GROUP_NAME,
        "count_pcre_pattern_38065e57e3369b91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38065e57e3369b91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38065e57e3369b91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38065e57e3369b91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38065e57e3369b91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38065e57e3369b91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38065e57e3369b91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38065e57e3369b91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38065e57e3369b91)]
    #[bench::space_run(args = (8usize), setup = setup_native_38065e57e3369b91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38065e57e3369b91)]
    #[bench::alternating(args = (10usize), setup = setup_native_38065e57e3369b91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38065e57e3369b91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38065e57e3369b91)]
    fn native_38065e57e3369b91(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38065e57e3369b91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38065e57e3369b91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38065E57E3369B91,
        GROUP_NAME,
        "count_rust_pattern_38065e57e3369b91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38065e57e3369b91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38065e57e3369b91)]
    fn rust_38065e57e3369b91(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38065e57e3369b91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38065e57e3369b91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38065E57E3369B91,
        GROUP_NAME,
        "count_rust_pattern_38065e57e3369b91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38065e57e3369b91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38065e57e3369b91)]
    fn reference_38065e57e3369b91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38065e57e3369b91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e4fe87f00b3a8d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3E4FE87F00B3A8D0, GROUP_NAME, "count_rust_a_z_3e4fe87f00b3a8d0")]
    #[bench::empty(args = (0usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e4fe87f00b3a8d0)]
    fn rust_3e4fe87f00b3a8d0(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e4fe87f00b3a8d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e4fe87f00b3a8d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E4FE87F00B3A8D0,
        GROUP_NAME,
        "count_rust_a_z_3e4fe87f00b3a8d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e4fe87f00b3a8d0)]
    fn reference_3e4fe87f00b3a8d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e4fe87f00b3a8d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cfc57dd6af9ac24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CFC57DD6AF9AC24,
        GROUP_NAME,
        "count_rust_a_s_s_z_4cfc57dd6af9ac24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cfc57dd6af9ac24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cfc57dd6af9ac24)]
    fn rust_4cfc57dd6af9ac24(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cfc57dd6af9ac24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cfc57dd6af9ac24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CFC57DD6AF9AC24,
        GROUP_NAME,
        "count_rust_a_s_s_z_4cfc57dd6af9ac24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cfc57dd6af9ac24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cfc57dd6af9ac24)]
    fn reference_4cfc57dd6af9ac24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cfc57dd6af9ac24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91eeb05f8d54095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91EEB05F8D54095F,
        GROUP_NAME,
        "count_pcre_pattern_91eeb05f8d54095f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::space_run(args = (8usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::alternating(args = (10usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91eeb05f8d54095f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91eeb05f8d54095f)]
    fn native_91eeb05f8d54095f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91eeb05f8d54095f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91eeb05f8d54095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91EEB05F8D54095F,
        GROUP_NAME,
        "count_rust_pattern_91eeb05f8d54095f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91eeb05f8d54095f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91eeb05f8d54095f)]
    fn rust_91eeb05f8d54095f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91eeb05f8d54095f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91eeb05f8d54095f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91EEB05F8D54095F,
        GROUP_NAME,
        "count_rust_pattern_91eeb05f8d54095f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91eeb05f8d54095f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91eeb05f8d54095f)]
    fn reference_91eeb05f8d54095f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91eeb05f8d54095f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a1e86eb7706069d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5A1E86EB7706069D, GROUP_NAME, "count_rust_a_w_5a1e86eb7706069d")]
    #[bench::empty(args = (0usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a1e86eb7706069d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a1e86eb7706069d)]
    fn rust_5a1e86eb7706069d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a1e86eb7706069d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a1e86eb7706069d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A1E86EB7706069D,
        GROUP_NAME,
        "count_rust_a_w_5a1e86eb7706069d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a1e86eb7706069d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a1e86eb7706069d)]
    fn reference_5a1e86eb7706069d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a1e86eb7706069d"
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
                criterion::BenchmarkId::new(NATIVE_1BB6F8C69359DE2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bb6f8c69359de2e(regime);
                    bencher.iter(|| native_1bb6f8c69359de2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BB6F8C69359DE2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bb6f8c69359de2e(regime);
                    bencher.iter(|| rust_1bb6f8c69359de2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BB6F8C69359DE2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bb6f8c69359de2e(regime);
                    bencher.iter(|| reference_1bb6f8c69359de2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E76127FB970019C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e76127fb970019c(regime);
                    bencher.iter(|| rust_1e76127fb970019c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E76127FB970019C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e76127fb970019c(regime);
                    bencher.iter(|| reference_1e76127fb970019c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_435BF68DE0C1FE0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_435bf68de0c1fe0f(regime);
                    bencher.iter(|| native_435bf68de0c1fe0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_435BF68DE0C1FE0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_435bf68de0c1fe0f(regime);
                    bencher.iter(|| rust_435bf68de0c1fe0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_435BF68DE0C1FE0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_435bf68de0c1fe0f(regime);
                    bencher.iter(|| reference_435bf68de0c1fe0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4EA634807E9F0C72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ea634807e9f0c72(regime);
                    bencher.iter(|| native_4ea634807e9f0c72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EA634807E9F0C72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ea634807e9f0c72(regime);
                    bencher.iter(|| rust_4ea634807e9f0c72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EA634807E9F0C72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ea634807e9f0c72(regime);
                    bencher.iter(|| reference_4ea634807e9f0c72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F13FB84B10C827A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f13fb84b10c827a(regime);
                    bencher.iter(|| rust_5f13fb84b10c827a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F13FB84B10C827A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f13fb84b10c827a(regime);
                    bencher.iter(|| reference_5f13fb84b10c827a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B9C38484D8A5763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b9c38484d8a5763(regime);
                    bencher.iter(|| native_6b9c38484d8a5763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B9C38484D8A5763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b9c38484d8a5763(regime);
                    bencher.iter(|| rust_6b9c38484d8a5763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B9C38484D8A5763.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b9c38484d8a5763(regime);
                    bencher.iter(|| reference_6b9c38484d8a5763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76A81BB99F968312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76a81bb99f968312(regime);
                    bencher.iter(|| native_76a81bb99f968312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76A81BB99F968312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76a81bb99f968312(regime);
                    bencher.iter(|| rust_76a81bb99f968312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76A81BB99F968312.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76a81bb99f968312(regime);
                    bencher.iter(|| reference_76a81bb99f968312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A16222582EA95FBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a16222582ea95fba(regime);
                    bencher.iter(|| native_a16222582ea95fba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A16222582EA95FBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a16222582ea95fba(regime);
                    bencher.iter(|| rust_a16222582ea95fba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A16222582EA95FBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a16222582ea95fba(regime);
                    bencher.iter(|| reference_a16222582ea95fba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2933744DC68585A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2933744dc68585a(regime);
                    bencher.iter(|| native_a2933744dc68585a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2933744DC68585A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2933744dc68585a(regime);
                    bencher.iter(|| rust_a2933744dc68585a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2933744DC68585A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2933744dc68585a(regime);
                    bencher.iter(|| reference_a2933744dc68585a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B07FE7D434A4BD2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b07fe7d434a4bd2e(regime);
                    bencher.iter(|| native_b07fe7d434a4bd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B07FE7D434A4BD2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b07fe7d434a4bd2e(regime);
                    bencher.iter(|| rust_b07fe7d434a4bd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B07FE7D434A4BD2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b07fe7d434a4bd2e(regime);
                    bencher.iter(|| reference_b07fe7d434a4bd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6D798520F48247C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6d798520f48247c(regime);
                    bencher.iter(|| native_c6d798520f48247c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D798520F48247C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d798520f48247c(regime);
                    bencher.iter(|| rust_c6d798520f48247c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D798520F48247C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d798520f48247c(regime);
                    bencher.iter(|| reference_c6d798520f48247c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCAC3B22B44D0460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcac3b22b44d0460(regime);
                    bencher.iter(|| native_dcac3b22b44d0460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCAC3B22B44D0460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcac3b22b44d0460(regime);
                    bencher.iter(|| rust_dcac3b22b44d0460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCAC3B22B44D0460.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcac3b22b44d0460(regime);
                    bencher.iter(|| reference_dcac3b22b44d0460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBB0622238391040.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbb0622238391040(regime);
                    bencher.iter(|| rust_fbb0622238391040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBB0622238391040.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbb0622238391040(regime);
                    bencher.iter(|| reference_fbb0622238391040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CBBF89C577F18E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1cbbf89c577f18e1(regime);
                    bencher.iter(|| native_1cbbf89c577f18e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CBBF89C577F18E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cbbf89c577f18e1(regime);
                    bencher.iter(|| rust_1cbbf89c577f18e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CBBF89C577F18E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cbbf89c577f18e1(regime);
                    bencher.iter(|| reference_1cbbf89c577f18e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B42B717191DF6378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b42b717191df6378(regime);
                    bencher.iter(|| native_b42b717191df6378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42B717191DF6378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42b717191df6378(regime);
                    bencher.iter(|| rust_b42b717191df6378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42B717191DF6378.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42b717191df6378(regime);
                    bencher.iter(|| reference_b42b717191df6378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B47D201CA81692EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b47d201ca81692eb(regime);
                    bencher.iter(|| native_b47d201ca81692eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B47D201CA81692EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b47d201ca81692eb(regime);
                    bencher.iter(|| rust_b47d201ca81692eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B47D201CA81692EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b47d201ca81692eb(regime);
                    bencher.iter(|| reference_b47d201ca81692eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2100ACAED140B270.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2100acaed140b270(regime);
                    bencher.iter(|| rust_2100acaed140b270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2100ACAED140B270.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2100acaed140b270(regime);
                    bencher.iter(|| reference_2100acaed140b270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FEA4711FC60BD476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fea4711fc60bd476(regime);
                    bencher.iter(|| native_fea4711fc60bd476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEA4711FC60BD476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fea4711fc60bd476(regime);
                    bencher.iter(|| rust_fea4711fc60bd476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEA4711FC60BD476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fea4711fc60bd476(regime);
                    bencher.iter(|| reference_fea4711fc60bd476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFCFC69A3859BA9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfcfc69a3859ba9b(regime);
                    bencher.iter(|| native_dfcfc69a3859ba9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFCFC69A3859BA9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfcfc69a3859ba9b(regime);
                    bencher.iter(|| rust_dfcfc69a3859ba9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFCFC69A3859BA9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfcfc69a3859ba9b(regime);
                    bencher.iter(|| reference_dfcfc69a3859ba9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83B842C59F8BFFF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83b842c59f8bfff0(regime);
                    bencher.iter(|| native_83b842c59f8bfff0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83B842C59F8BFFF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83b842c59f8bfff0(regime);
                    bencher.iter(|| rust_83b842c59f8bfff0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83B842C59F8BFFF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83b842c59f8bfff0(regime);
                    bencher.iter(|| reference_83b842c59f8bfff0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8B0226B7B70C4F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8b0226b7b70c4f0(regime);
                    bencher.iter(|| native_d8b0226b7b70c4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8B0226B7B70C4F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8b0226b7b70c4f0(regime);
                    bencher.iter(|| rust_d8b0226b7b70c4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8B0226B7B70C4F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8b0226b7b70c4f0(regime);
                    bencher.iter(|| reference_d8b0226b7b70c4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0838AE257036AD98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0838ae257036ad98(regime);
                    bencher.iter(|| native_0838ae257036ad98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0838AE257036AD98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0838ae257036ad98(regime);
                    bencher.iter(|| rust_0838ae257036ad98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0838AE257036AD98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0838ae257036ad98(regime);
                    bencher.iter(|| reference_0838ae257036ad98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10914B6C97B9CB94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10914b6c97b9cb94(regime);
                    bencher.iter(|| rust_10914b6c97b9cb94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10914B6C97B9CB94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10914b6c97b9cb94(regime);
                    bencher.iter(|| reference_10914b6c97b9cb94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A6BBC4618210C00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a6bbc4618210c00(regime);
                    bencher.iter(|| rust_8a6bbc4618210c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A6BBC4618210C00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a6bbc4618210c00(regime);
                    bencher.iter(|| reference_8a6bbc4618210c00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D690CAB46FF25906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d690cab46ff25906(regime);
                    bencher.iter(|| native_d690cab46ff25906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D690CAB46FF25906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d690cab46ff25906(regime);
                    bencher.iter(|| rust_d690cab46ff25906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D690CAB46FF25906.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d690cab46ff25906(regime);
                    bencher.iter(|| reference_d690cab46ff25906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1FB911FEDCEFA597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1fb911fedcefa597(regime);
                    bencher.iter(|| native_1fb911fedcefa597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FB911FEDCEFA597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fb911fedcefa597(regime);
                    bencher.iter(|| rust_1fb911fedcefa597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FB911FEDCEFA597.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fb911fedcefa597(regime);
                    bencher.iter(|| reference_1fb911fedcefa597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BC1C12F635590FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bc1c12f635590fb(regime);
                    bencher.iter(|| rust_0bc1c12f635590fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BC1C12F635590FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bc1c12f635590fb(regime);
                    bencher.iter(|| reference_0bc1c12f635590fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38065E57E3369B91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38065e57e3369b91(regime);
                    bencher.iter(|| native_38065e57e3369b91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38065E57E3369B91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38065e57e3369b91(regime);
                    bencher.iter(|| rust_38065e57e3369b91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38065E57E3369B91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38065e57e3369b91(regime);
                    bencher.iter(|| reference_38065e57e3369b91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E4FE87F00B3A8D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e4fe87f00b3a8d0(regime);
                    bencher.iter(|| rust_3e4fe87f00b3a8d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E4FE87F00B3A8D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e4fe87f00b3a8d0(regime);
                    bencher.iter(|| reference_3e4fe87f00b3a8d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CFC57DD6AF9AC24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cfc57dd6af9ac24(regime);
                    bencher.iter(|| rust_4cfc57dd6af9ac24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CFC57DD6AF9AC24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cfc57dd6af9ac24(regime);
                    bencher.iter(|| reference_4cfc57dd6af9ac24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91EEB05F8D54095F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91eeb05f8d54095f(regime);
                    bencher.iter(|| native_91eeb05f8d54095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91EEB05F8D54095F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91eeb05f8d54095f(regime);
                    bencher.iter(|| rust_91eeb05f8d54095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91EEB05F8D54095F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91eeb05f8d54095f(regime);
                    bencher.iter(|| reference_91eeb05f8d54095f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A1E86EB7706069D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a1e86eb7706069d(regime);
                    bencher.iter(|| rust_5a1e86eb7706069d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A1E86EB7706069D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a1e86eb7706069d(regime);
                    bencher.iter(|| reference_5a1e86eb7706069d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1BB6F8C69359DE2E , RUST_1BB6F8C69359DE2E , REFERENCE_1BB6F8C69359DE2E , RUST_1E76127FB970019C , REFERENCE_1E76127FB970019C , NATIVE_435BF68DE0C1FE0F , RUST_435BF68DE0C1FE0F , REFERENCE_435BF68DE0C1FE0F , NATIVE_4EA634807E9F0C72 , RUST_4EA634807E9F0C72 , REFERENCE_4EA634807E9F0C72 , RUST_5F13FB84B10C827A , REFERENCE_5F13FB84B10C827A , NATIVE_6B9C38484D8A5763 , RUST_6B9C38484D8A5763 , REFERENCE_6B9C38484D8A5763 , NATIVE_76A81BB99F968312 , RUST_76A81BB99F968312 , REFERENCE_76A81BB99F968312 , NATIVE_A16222582EA95FBA , RUST_A16222582EA95FBA , REFERENCE_A16222582EA95FBA , NATIVE_A2933744DC68585A , RUST_A2933744DC68585A , REFERENCE_A2933744DC68585A , NATIVE_B07FE7D434A4BD2E , RUST_B07FE7D434A4BD2E , REFERENCE_B07FE7D434A4BD2E , NATIVE_C6D798520F48247C , RUST_C6D798520F48247C , REFERENCE_C6D798520F48247C , NATIVE_DCAC3B22B44D0460 , RUST_DCAC3B22B44D0460 , REFERENCE_DCAC3B22B44D0460 , RUST_FBB0622238391040 , REFERENCE_FBB0622238391040 , NATIVE_1CBBF89C577F18E1 , RUST_1CBBF89C577F18E1 , REFERENCE_1CBBF89C577F18E1 , NATIVE_B42B717191DF6378 , RUST_B42B717191DF6378 , REFERENCE_B42B717191DF6378 , NATIVE_B47D201CA81692EB , RUST_B47D201CA81692EB , REFERENCE_B47D201CA81692EB , RUST_2100ACAED140B270 , REFERENCE_2100ACAED140B270 , NATIVE_FEA4711FC60BD476 , RUST_FEA4711FC60BD476 , REFERENCE_FEA4711FC60BD476 , NATIVE_DFCFC69A3859BA9B , RUST_DFCFC69A3859BA9B , REFERENCE_DFCFC69A3859BA9B , NATIVE_83B842C59F8BFFF0 , RUST_83B842C59F8BFFF0 , REFERENCE_83B842C59F8BFFF0 , NATIVE_D8B0226B7B70C4F0 , RUST_D8B0226B7B70C4F0 , REFERENCE_D8B0226B7B70C4F0 , NATIVE_0838AE257036AD98 , RUST_0838AE257036AD98 , REFERENCE_0838AE257036AD98 , RUST_10914B6C97B9CB94 , REFERENCE_10914B6C97B9CB94 , RUST_8A6BBC4618210C00 , REFERENCE_8A6BBC4618210C00 , NATIVE_D690CAB46FF25906 , RUST_D690CAB46FF25906 , REFERENCE_D690CAB46FF25906 , NATIVE_1FB911FEDCEFA597 , RUST_1FB911FEDCEFA597 , REFERENCE_1FB911FEDCEFA597 , RUST_0BC1C12F635590FB , REFERENCE_0BC1C12F635590FB , NATIVE_38065E57E3369B91 , RUST_38065E57E3369B91 , REFERENCE_38065E57E3369B91 , RUST_3E4FE87F00B3A8D0 , REFERENCE_3E4FE87F00B3A8D0 , RUST_4CFC57DD6AF9AC24 , REFERENCE_4CFC57DD6AF9AC24 , NATIVE_91EEB05F8D54095F , RUST_91EEB05F8D54095F , REFERENCE_91EEB05F8D54095F , RUST_5A1E86EB7706069D , REFERENCE_5A1E86EB7706069D] , } , } ,);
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
