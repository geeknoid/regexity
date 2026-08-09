//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_008";
regexity::regex!(Native0, "^\\* [0-9]+ FETCH [0-9UID( ]+", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\* [0-9]+ FETCH [0-9UID( ]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^data:[a-z]+\\/[a-z]+;", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^data:[a-z]+\\/[a-z]+;", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\+[0-9]{5,30}$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\+[0-9]{5,30}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^#[0-9a-f]{6}$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^#[0-9a-f]{6}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^0x[a-f0-9]{6}$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^0x[a-f0-9]{6}$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\#[0-9a-fA-F]{3}[0-9a-fA-F]{3}?$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\#[0-9a-fA-F]{3}[0-9a-fA-F]{3}?$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^<\\?php \\$[a-z]{3,30} = '", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^<\\?php \\$[a-z]{3,30} = '", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^cve-[0-9]{4}-[0-9]{4,9}$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^cve-[0-9]{4}-[0-9]{4,9}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\* VANISHED [()EARLIER]*", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\* VANISHED [()EARLIER]*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^oc[0-9a-z]*$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^oc[0-9a-z]*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^192\\.168\\.*", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^192\\.168\\.*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^localhost(\\.localdomain)?\\.?$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^localhost(\\.localdomain)?\\.?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^http://((?:www)\\.)?gnupg\\.org/",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^http://((?:www)\\.)?gnupg\\.org/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^http(s)?:\\/\\/", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^http(s)?:\\/\\/", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\Ahttps://(www\\.)?reddit\\.com", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\Ahttps://(www\\.)?reddit\\.com", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^-O[0-9zs]?$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^-O[0-9zs]?$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^last[ -]?week$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^last[ -]?week$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^last[ -]?month$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^last[ -]?month$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^last[ -]?year$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^last[ -]?year$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\Ain:whispers?\\z", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\Ain:whispers?\\z", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\Ain:bots?\\z", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\Ain:bots?\\z", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\Ain:humans?\\z", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\Ain:humans?\\z", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\Atime(?:stamp)?\\b", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\Atime(?:stamp)?\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^version(?:::vpp)?\\b", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^version(?:::vpp)?\\b", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\A--?(\\[no-\\])?", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\A--?(\\[no-\\])?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\Afiletypes?:([a-zA-Z0-9,\\-_]+)\\z",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\Afiletypes?:([a-zA-Z0-9,\\-_]+)\\z",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^http://downloads?\\.sourceforge\\.net/",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^http://downloads?\\.sourceforge\\.net/",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^https?://fossies\\.org/", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^https?://fossies\\.org/", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\+\\+\\+ \"?b/", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\+\\+\\+ \"?b/", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^-f(?:no-)?inline-functions-called-once",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^-f(?:no-)?inline-functions-called-once",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^homebrew/(?:homebrew-)?cask/", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^homebrew/(?:homebrew-)?cask/", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^https?://files\\.pythonhosted\\.org/packages/",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^https?://files\\.pythonhosted\\.org/packages/",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11752usize,
        id: "eaa9955b0cc4ec69",
        pattern: "^\\* [0-9]+ FETCH [0-9UID( ]+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 12457usize,
        id: "6a5245796dddc795",
        pattern: "^data:[a-z]+\\/[a-z]+;",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Routing/Asset.php",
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
        index: 11767usize,
        id: "3ce89a8ee940e7fa",
        pattern: "^\\+[0-9]{5,30}$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/MobileMessaging/API.php",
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
        index: 8692usize,
        id: "526eec510059ddcc",
        pattern: "^#[0-9a-f]{6}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/Tag.php",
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
        index: 10509usize,
        id: "d7e7983f07c1e107",
        pattern: "^0x[a-f0-9]{6}$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Page/Medium/ImageMedium.php",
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
        index: 11694usize,
        id: "e9b0a016dc1424f3",
        pattern: "^\\#[0-9a-fA-F]{3}[0-9a-fA-F]{3}?$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Data/Validation.php",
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
        index: 10585usize,
        id: "a1df4b8178a2c672",
        pattern: "^<\\?php \\$[a-z]{3,30} = '",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 12435usize,
        id: "4dc333928f07071c",
        pattern: "^cve-[0-9]{4}-[0-9]{4,9}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 11751usize,
        id: "82b2bfc81cca346c",
        pattern: "^\\* VANISHED [()EARLIER]*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 12748usize,
        id: "e6666e5548a4e6eb",
        pattern: "^oc[0-9a-z]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/models/ThemeExport.php",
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
        index: 10518usize,
        id: "3bc116a9d7a103c6",
        pattern: "^192\\.168\\.*",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 12705usize,
        id: "1a7f11dc1581b362",
        pattern: "^localhost(\\.localdomain)?\\.?$",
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
        index: 12572usize,
        id: "36e32fb156a4c8b2",
        pattern: "^http://((?:www)\\.)?gnupg\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 12571usize,
        id: "a8d2904cf28c883a",
        pattern: "^http(s)?:\\/\\/",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-simplepie-file.php",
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
        index: 7220usize,
        id: "d87b4ce80d8359ff",
        pattern: "\\Ahttps://(www\\.)?reddit\\.com",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/reddit_tag.rb",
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
        index: 10354usize,
        id: "6421308b38f1d8c9",
        pattern: "^-O[0-9zs]?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 12692usize,
        id: "15875326399880e7",
        pattern: "^last[ -]?week$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Date.php",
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
        index: 12691usize,
        id: "c3b6fe4b5ef7b78f",
        pattern: "^last[ -]?month$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Date.php",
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
        index: 12693usize,
        id: "d95d690102511c94",
        pattern: "^last[ -]?year$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Date.php",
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
        index: 7257usize,
        id: "a1204ef431c1fdfd",
        pattern: "\\Ain:whispers?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 7254usize,
        id: "d6afe6053a64f836",
        pattern: "\\Ain:bots?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 7256usize,
        id: "f149b9107edefd9a",
        pattern: "\\Ain:humans?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 7266usize,
        id: "a26a457372f98fbd",
        pattern: "\\Atime(?:stamp)?\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/mysql/schema_dumper.rb",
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
        index: 12937usize,
        id: "aadc3901b380e1d4",
        pattern: "^version(?:::vpp)?\\b",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 7059usize,
        id: "d21b43315c3622c7",
        pattern: "\\A--?(\\[no-\\])?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cli/parser.rb",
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
        index: 7211usize,
        id: "16c72dee7a4b18f2",
        pattern: "\\Afiletypes?:([a-zA-Z0-9,\\-_]+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 12589usize,
        id: "03f6fa1703d075ff",
        pattern: "^http://downloads?\\.sourceforge\\.net/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12648usize,
        id: "3392f69cb4a1e41a",
        pattern: "^https?://fossies\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 11770usize,
        id: "68af038e2e1ce710",
        pattern: "^\\+\\+\\+ \"?b/",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 10365usize,
        id: "6ea0d2dfe57447f6",
        pattern: "^-f(?:no-)?inline-functions-called-once",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 12564usize,
        id: "889f53fce9dcb4b5",
        pattern: "^homebrew/(?:homebrew-)?cask/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/cask_loader.rb",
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
        index: 12647usize,
        id: "9c466ff50b2215fc",
        pattern: "^https?://files\\.pythonhosted\\.org/packages/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/resource_auditor.rb",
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
    fn setup_rust_eaa9955b0cc4ec69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAA9955B0CC4EC69,
        GROUP_NAME,
        "count_rust_0_9_fetch_0_eaa9955b0cc4ec69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaa9955b0cc4ec69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaa9955b0cc4ec69)]
    fn rust_eaa9955b0cc4ec69(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaa9955b0cc4ec69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaa9955b0cc4ec69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAA9955B0CC4EC69,
        GROUP_NAME,
        "count_rust_0_9_fetch_0_eaa9955b0cc4ec69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaa9955b0cc4ec69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaa9955b0cc4ec69)]
    fn reference_eaa9955b0cc4ec69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaa9955b0cc4ec69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a5245796dddc795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A5245796DDDC795,
        GROUP_NAME,
        "count_rust_data_a_z_a_6a5245796dddc795"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a5245796dddc795)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a5245796dddc795)]
    fn rust_6a5245796dddc795(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a5245796dddc795"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a5245796dddc795(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A5245796DDDC795,
        GROUP_NAME,
        "count_rust_data_a_z_a_6a5245796dddc795"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a5245796dddc795)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a5245796dddc795)]
    fn reference_6a5245796dddc795(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a5245796dddc795"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ce89a8ee940e7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CE89A8EE940E7FA,
        GROUP_NAME,
        "count_pcre_0_9_5_30_3ce89a8ee940e7fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ce89a8ee940e7fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ce89a8ee940e7fa)]
    fn native_3ce89a8ee940e7fa(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ce89a8ee940e7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ce89a8ee940e7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CE89A8EE940E7FA,
        GROUP_NAME,
        "count_rust_0_9_5_30_3ce89a8ee940e7fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ce89a8ee940e7fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ce89a8ee940e7fa)]
    fn rust_3ce89a8ee940e7fa(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ce89a8ee940e7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ce89a8ee940e7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CE89A8EE940E7FA,
        GROUP_NAME,
        "count_rust_0_9_5_30_3ce89a8ee940e7fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ce89a8ee940e7fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ce89a8ee940e7fa)]
    fn reference_3ce89a8ee940e7fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ce89a8ee940e7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_526eec510059ddcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_526EEC510059DDCC,
        GROUP_NAME,
        "count_pcre_0_9a_f_6_526eec510059ddcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_526eec510059ddcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_526eec510059ddcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_526eec510059ddcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_526eec510059ddcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_526eec510059ddcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_526eec510059ddcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_526eec510059ddcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_526eec510059ddcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_526eec510059ddcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_526eec510059ddcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_526eec510059ddcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_526eec510059ddcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_526eec510059ddcc)]
    fn native_526eec510059ddcc(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_526eec510059ddcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_526eec510059ddcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_526EEC510059DDCC,
        GROUP_NAME,
        "count_rust_0_9a_f_6_526eec510059ddcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_526eec510059ddcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_526eec510059ddcc)]
    fn rust_526eec510059ddcc(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_526eec510059ddcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_526eec510059ddcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_526EEC510059DDCC,
        GROUP_NAME,
        "count_rust_0_9a_f_6_526eec510059ddcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_526eec510059ddcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_526eec510059ddcc)]
    fn reference_526eec510059ddcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_526eec510059ddcc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7e7983f07c1e107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7E7983F07C1E107,
        GROUP_NAME,
        "count_pcre_0x_a_f0_9_d7e7983f07c1e107"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7e7983f07c1e107)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7e7983f07c1e107)]
    fn native_d7e7983f07c1e107(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7e7983f07c1e107"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7e7983f07c1e107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7E7983F07C1E107,
        GROUP_NAME,
        "count_rust_0x_a_f0_9_d7e7983f07c1e107"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7e7983f07c1e107)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7e7983f07c1e107)]
    fn rust_d7e7983f07c1e107(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7e7983f07c1e107"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7e7983f07c1e107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7E7983F07C1E107,
        GROUP_NAME,
        "count_rust_0x_a_f0_9_d7e7983f07c1e107"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7e7983f07c1e107)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7e7983f07c1e107)]
    fn reference_d7e7983f07c1e107(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7e7983f07c1e107"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9b0a016dc1424f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9B0A016DC1424F3,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_e9b0a016dc1424f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9b0a016dc1424f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9b0a016dc1424f3)]
    fn native_e9b0a016dc1424f3(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9b0a016dc1424f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9b0a016dc1424f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9B0A016DC1424F3,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e9b0a016dc1424f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9b0a016dc1424f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9b0a016dc1424f3)]
    fn rust_e9b0a016dc1424f3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9b0a016dc1424f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9b0a016dc1424f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9B0A016DC1424F3,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e9b0a016dc1424f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9b0a016dc1424f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9b0a016dc1424f3)]
    fn reference_e9b0a016dc1424f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9b0a016dc1424f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1df4b8178a2c672(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1DF4B8178A2C672,
        GROUP_NAME,
        "count_rust_php_a_z_3_a1df4b8178a2c672"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1df4b8178a2c672)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1df4b8178a2c672)]
    fn rust_a1df4b8178a2c672(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1df4b8178a2c672"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1df4b8178a2c672(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1DF4B8178A2C672,
        GROUP_NAME,
        "count_rust_php_a_z_3_a1df4b8178a2c672"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1df4b8178a2c672)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1df4b8178a2c672)]
    fn reference_a1df4b8178a2c672(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1df4b8178a2c672"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4dc333928f07071c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DC333928F07071C,
        GROUP_NAME,
        "count_pcre_cve_0_9_4_4dc333928f07071c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4dc333928f07071c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4dc333928f07071c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4dc333928f07071c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4dc333928f07071c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4dc333928f07071c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4dc333928f07071c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4dc333928f07071c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4dc333928f07071c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4dc333928f07071c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4dc333928f07071c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4dc333928f07071c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4dc333928f07071c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4dc333928f07071c)]
    fn native_4dc333928f07071c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4dc333928f07071c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dc333928f07071c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DC333928F07071C,
        GROUP_NAME,
        "count_rust_cve_0_9_4_4dc333928f07071c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dc333928f07071c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dc333928f07071c)]
    fn rust_4dc333928f07071c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dc333928f07071c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dc333928f07071c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DC333928F07071C,
        GROUP_NAME,
        "count_rust_cve_0_9_4_4dc333928f07071c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dc333928f07071c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dc333928f07071c)]
    fn reference_4dc333928f07071c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dc333928f07071c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82b2bfc81cca346c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82B2BFC81CCA346C,
        GROUP_NAME,
        "count_rust_vanished_earlier_82b2bfc81cca346c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82b2bfc81cca346c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82b2bfc81cca346c)]
    fn rust_82b2bfc81cca346c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82b2bfc81cca346c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82b2bfc81cca346c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82B2BFC81CCA346C,
        GROUP_NAME,
        "count_rust_vanished_earlier_82b2bfc81cca346c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82b2bfc81cca346c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82b2bfc81cca346c)]
    fn reference_82b2bfc81cca346c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82b2bfc81cca346c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6666e5548a4e6eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6666E5548A4E6EB,
        GROUP_NAME,
        "count_pcre_oc_0_9a_z_e6666e5548a4e6eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6666e5548a4e6eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6666e5548a4e6eb)]
    fn native_e6666e5548a4e6eb(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6666e5548a4e6eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6666e5548a4e6eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6666E5548A4E6EB,
        GROUP_NAME,
        "count_rust_oc_0_9a_z_e6666e5548a4e6eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6666e5548a4e6eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6666e5548a4e6eb)]
    fn rust_e6666e5548a4e6eb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6666e5548a4e6eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6666e5548a4e6eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6666E5548A4E6EB,
        GROUP_NAME,
        "count_rust_oc_0_9a_z_e6666e5548a4e6eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6666e5548a4e6eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6666e5548a4e6eb)]
    fn reference_e6666e5548a4e6eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6666e5548a4e6eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bc116a9d7a103c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BC116A9D7A103C6,
        GROUP_NAME,
        "count_rust_192_168_3bc116a9d7a103c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bc116a9d7a103c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bc116a9d7a103c6)]
    fn rust_3bc116a9d7a103c6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bc116a9d7a103c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bc116a9d7a103c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BC116A9D7A103C6,
        GROUP_NAME,
        "count_rust_192_168_3bc116a9d7a103c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bc116a9d7a103c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bc116a9d7a103c6)]
    fn reference_3bc116a9d7a103c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bc116a9d7a103c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a7f11dc1581b362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A7F11DC1581B362,
        GROUP_NAME,
        "count_pcre_localhost_localdomain_1a7f11dc1581b362"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a7f11dc1581b362)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a7f11dc1581b362)]
    fn native_1a7f11dc1581b362(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a7f11dc1581b362"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a7f11dc1581b362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A7F11DC1581B362,
        GROUP_NAME,
        "count_rust_localhost_localdomain_1a7f11dc1581b362"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a7f11dc1581b362)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a7f11dc1581b362)]
    fn rust_1a7f11dc1581b362(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a7f11dc1581b362"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a7f11dc1581b362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A7F11DC1581B362,
        GROUP_NAME,
        "count_rust_localhost_localdomain_1a7f11dc1581b362"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a7f11dc1581b362)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a7f11dc1581b362)]
    fn reference_1a7f11dc1581b362(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a7f11dc1581b362"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36e32fb156a4c8b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36E32FB156A4C8B2,
        GROUP_NAME,
        "count_rust_http_www_gnupg_org_36e32fb156a4c8b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36e32fb156a4c8b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36e32fb156a4c8b2)]
    fn rust_36e32fb156a4c8b2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36e32fb156a4c8b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36e32fb156a4c8b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36E32FB156A4C8B2,
        GROUP_NAME,
        "count_rust_http_www_gnupg_org_36e32fb156a4c8b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36e32fb156a4c8b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36e32fb156a4c8b2)]
    fn reference_36e32fb156a4c8b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36e32fb156a4c8b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8d2904cf28c883a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8D2904CF28C883A,
        GROUP_NAME,
        "count_rust_http_s_a8d2904cf28c883a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8d2904cf28c883a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8d2904cf28c883a)]
    fn rust_a8d2904cf28c883a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8d2904cf28c883a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8d2904cf28c883a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8D2904CF28C883A,
        GROUP_NAME,
        "count_rust_http_s_a8d2904cf28c883a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8d2904cf28c883a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8d2904cf28c883a)]
    fn reference_a8d2904cf28c883a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8d2904cf28c883a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d87b4ce80d8359ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D87B4CE80D8359FF,
        GROUP_NAME,
        "count_rust_ahttps_www_reddit_com_d87b4ce80d8359ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d87b4ce80d8359ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d87b4ce80d8359ff)]
    fn rust_d87b4ce80d8359ff(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d87b4ce80d8359ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d87b4ce80d8359ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D87B4CE80D8359FF,
        GROUP_NAME,
        "count_rust_ahttps_www_reddit_com_d87b4ce80d8359ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d87b4ce80d8359ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d87b4ce80d8359ff)]
    fn reference_d87b4ce80d8359ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d87b4ce80d8359ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6421308b38f1d8c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6421308B38F1D8C9,
        GROUP_NAME,
        "count_pcre_o_0_9zs_6421308b38f1d8c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6421308b38f1d8c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6421308b38f1d8c9)]
    fn native_6421308b38f1d8c9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6421308b38f1d8c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6421308b38f1d8c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6421308B38F1D8C9,
        GROUP_NAME,
        "count_rust_o_0_9zs_6421308b38f1d8c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6421308b38f1d8c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6421308b38f1d8c9)]
    fn rust_6421308b38f1d8c9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6421308b38f1d8c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6421308b38f1d8c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6421308B38F1D8C9,
        GROUP_NAME,
        "count_rust_o_0_9zs_6421308b38f1d8c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6421308b38f1d8c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6421308b38f1d8c9)]
    fn reference_6421308b38f1d8c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6421308b38f1d8c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15875326399880e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15875326399880E7,
        GROUP_NAME,
        "count_pcre_last_week_15875326399880e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15875326399880e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15875326399880e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15875326399880e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15875326399880e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15875326399880e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15875326399880e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15875326399880e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15875326399880e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_15875326399880e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15875326399880e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_15875326399880e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15875326399880e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15875326399880e7)]
    fn native_15875326399880e7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15875326399880e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15875326399880e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15875326399880E7,
        GROUP_NAME,
        "count_rust_last_week_15875326399880e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15875326399880e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15875326399880e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15875326399880e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15875326399880e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15875326399880e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15875326399880e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15875326399880e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15875326399880e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15875326399880e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15875326399880e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15875326399880e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15875326399880e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15875326399880e7)]
    fn rust_15875326399880e7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15875326399880e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15875326399880e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15875326399880E7,
        GROUP_NAME,
        "count_rust_last_week_15875326399880e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15875326399880e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15875326399880e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15875326399880e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15875326399880e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15875326399880e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15875326399880e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15875326399880e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15875326399880e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15875326399880e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15875326399880e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15875326399880e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15875326399880e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15875326399880e7)]
    fn reference_15875326399880e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15875326399880e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3b6fe4b5ef7b78f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3B6FE4B5EF7B78F,
        GROUP_NAME,
        "count_pcre_last_month_c3b6fe4b5ef7b78f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3b6fe4b5ef7b78f)]
    fn native_c3b6fe4b5ef7b78f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3b6fe4b5ef7b78f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3b6fe4b5ef7b78f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3B6FE4B5EF7B78F,
        GROUP_NAME,
        "count_rust_last_month_c3b6fe4b5ef7b78f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3b6fe4b5ef7b78f)]
    fn rust_c3b6fe4b5ef7b78f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3b6fe4b5ef7b78f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3b6fe4b5ef7b78f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3B6FE4B5EF7B78F,
        GROUP_NAME,
        "count_rust_last_month_c3b6fe4b5ef7b78f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3b6fe4b5ef7b78f)]
    fn reference_c3b6fe4b5ef7b78f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3b6fe4b5ef7b78f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d95d690102511c94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D95D690102511C94,
        GROUP_NAME,
        "count_pcre_last_year_d95d690102511c94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d95d690102511c94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d95d690102511c94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d95d690102511c94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d95d690102511c94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d95d690102511c94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d95d690102511c94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d95d690102511c94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d95d690102511c94)]
    #[bench::space_run(args = (8usize), setup = setup_native_d95d690102511c94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d95d690102511c94)]
    #[bench::alternating(args = (10usize), setup = setup_native_d95d690102511c94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d95d690102511c94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d95d690102511c94)]
    fn native_d95d690102511c94(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d95d690102511c94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d95d690102511c94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D95D690102511C94,
        GROUP_NAME,
        "count_rust_last_year_d95d690102511c94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d95d690102511c94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d95d690102511c94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d95d690102511c94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d95d690102511c94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d95d690102511c94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d95d690102511c94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d95d690102511c94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d95d690102511c94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d95d690102511c94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d95d690102511c94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d95d690102511c94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d95d690102511c94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d95d690102511c94)]
    fn rust_d95d690102511c94(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d95d690102511c94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d95d690102511c94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D95D690102511C94,
        GROUP_NAME,
        "count_rust_last_year_d95d690102511c94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d95d690102511c94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d95d690102511c94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d95d690102511c94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d95d690102511c94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d95d690102511c94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d95d690102511c94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d95d690102511c94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d95d690102511c94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d95d690102511c94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d95d690102511c94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d95d690102511c94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d95d690102511c94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d95d690102511c94)]
    fn reference_d95d690102511c94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d95d690102511c94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1204ef431c1fdfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1204EF431C1FDFD,
        GROUP_NAME,
        "count_rust_ain_whispers_z_a1204ef431c1fdfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1204ef431c1fdfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1204ef431c1fdfd)]
    fn rust_a1204ef431c1fdfd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1204ef431c1fdfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1204ef431c1fdfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1204EF431C1FDFD,
        GROUP_NAME,
        "count_rust_ain_whispers_z_a1204ef431c1fdfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1204ef431c1fdfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1204ef431c1fdfd)]
    fn reference_a1204ef431c1fdfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1204ef431c1fdfd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6afe6053a64f836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6AFE6053A64F836,
        GROUP_NAME,
        "count_rust_ain_bots_z_d6afe6053a64f836"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6afe6053a64f836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6afe6053a64f836)]
    fn rust_d6afe6053a64f836(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6afe6053a64f836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6afe6053a64f836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6AFE6053A64F836,
        GROUP_NAME,
        "count_rust_ain_bots_z_d6afe6053a64f836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6afe6053a64f836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6afe6053a64f836)]
    fn reference_d6afe6053a64f836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6afe6053a64f836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f149b9107edefd9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F149B9107EDEFD9A,
        GROUP_NAME,
        "count_rust_ain_humans_z_f149b9107edefd9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f149b9107edefd9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f149b9107edefd9a)]
    fn rust_f149b9107edefd9a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f149b9107edefd9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f149b9107edefd9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F149B9107EDEFD9A,
        GROUP_NAME,
        "count_rust_ain_humans_z_f149b9107edefd9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f149b9107edefd9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f149b9107edefd9a)]
    fn reference_f149b9107edefd9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f149b9107edefd9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a26a457372f98fbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A26A457372F98FBD,
        GROUP_NAME,
        "count_rust_atime_stamp_b_a26a457372f98fbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a26a457372f98fbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a26a457372f98fbd)]
    fn rust_a26a457372f98fbd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a26a457372f98fbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a26a457372f98fbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A26A457372F98FBD,
        GROUP_NAME,
        "count_rust_atime_stamp_b_a26a457372f98fbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a26a457372f98fbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a26a457372f98fbd)]
    fn reference_a26a457372f98fbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a26a457372f98fbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aadc3901b380e1d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AADC3901B380E1D4,
        GROUP_NAME,
        "count_rust_version_vpp_b_aadc3901b380e1d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aadc3901b380e1d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aadc3901b380e1d4)]
    fn rust_aadc3901b380e1d4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aadc3901b380e1d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aadc3901b380e1d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AADC3901B380E1D4,
        GROUP_NAME,
        "count_rust_version_vpp_b_aadc3901b380e1d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aadc3901b380e1d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aadc3901b380e1d4)]
    fn reference_aadc3901b380e1d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aadc3901b380e1d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d21b43315c3622c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D21B43315C3622C7, GROUP_NAME, "count_rust_a_no_d21b43315c3622c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d21b43315c3622c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d21b43315c3622c7)]
    fn rust_d21b43315c3622c7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d21b43315c3622c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d21b43315c3622c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D21B43315C3622C7,
        GROUP_NAME,
        "count_rust_a_no_d21b43315c3622c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d21b43315c3622c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d21b43315c3622c7)]
    fn reference_d21b43315c3622c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d21b43315c3622c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16c72dee7a4b18f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16C72DEE7A4B18F2,
        GROUP_NAME,
        "count_rust_afiletypes_a_za_z0_16c72dee7a4b18f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16c72dee7a4b18f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16c72dee7a4b18f2)]
    fn rust_16c72dee7a4b18f2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16c72dee7a4b18f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16c72dee7a4b18f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16C72DEE7A4B18F2,
        GROUP_NAME,
        "count_rust_afiletypes_a_za_z0_16c72dee7a4b18f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16c72dee7a4b18f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16c72dee7a4b18f2)]
    fn reference_16c72dee7a4b18f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16c72dee7a4b18f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03f6fa1703d075ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03F6FA1703D075FF,
        GROUP_NAME,
        "count_rust_http_downloads_sourceforge_n_03f6fa1703d075ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03f6fa1703d075ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03f6fa1703d075ff)]
    fn rust_03f6fa1703d075ff(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03f6fa1703d075ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f6fa1703d075ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F6FA1703D075FF,
        GROUP_NAME,
        "count_rust_http_downloads_sourceforge_n_03f6fa1703d075ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f6fa1703d075ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f6fa1703d075ff)]
    fn reference_03f6fa1703d075ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f6fa1703d075ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3392f69cb4a1e41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3392F69CB4A1E41A,
        GROUP_NAME,
        "count_rust_https_fossies_org_3392f69cb4a1e41a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3392f69cb4a1e41a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3392f69cb4a1e41a)]
    fn rust_3392f69cb4a1e41a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3392f69cb4a1e41a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3392f69cb4a1e41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3392F69CB4A1E41A,
        GROUP_NAME,
        "count_rust_https_fossies_org_3392f69cb4a1e41a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3392f69cb4a1e41a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3392f69cb4a1e41a)]
    fn reference_3392f69cb4a1e41a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3392f69cb4a1e41a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68af038e2e1ce710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68AF038E2E1CE710, GROUP_NAME, "count_rust_b_68af038e2e1ce710")]
    #[bench::empty(args = (0usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68af038e2e1ce710)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68af038e2e1ce710)]
    fn rust_68af038e2e1ce710(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68af038e2e1ce710"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68af038e2e1ce710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68AF038E2E1CE710,
        GROUP_NAME,
        "count_rust_b_68af038e2e1ce710"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68af038e2e1ce710)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68af038e2e1ce710)]
    fn reference_68af038e2e1ce710(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68af038e2e1ce710"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ea0d2dfe57447f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EA0D2DFE57447F6,
        GROUP_NAME,
        "count_rust_f_no_inline_functions_6ea0d2dfe57447f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ea0d2dfe57447f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ea0d2dfe57447f6)]
    fn rust_6ea0d2dfe57447f6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ea0d2dfe57447f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ea0d2dfe57447f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EA0D2DFE57447F6,
        GROUP_NAME,
        "count_rust_f_no_inline_functions_6ea0d2dfe57447f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ea0d2dfe57447f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ea0d2dfe57447f6)]
    fn reference_6ea0d2dfe57447f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ea0d2dfe57447f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_889f53fce9dcb4b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_889F53FCE9DCB4B5,
        GROUP_NAME,
        "count_rust_homebrew_homebrew_cask_889f53fce9dcb4b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_889f53fce9dcb4b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_889f53fce9dcb4b5)]
    fn rust_889f53fce9dcb4b5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_889f53fce9dcb4b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_889f53fce9dcb4b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_889F53FCE9DCB4B5,
        GROUP_NAME,
        "count_rust_homebrew_homebrew_cask_889f53fce9dcb4b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_889f53fce9dcb4b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_889f53fce9dcb4b5)]
    fn reference_889f53fce9dcb4b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_889f53fce9dcb4b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c466ff50b2215fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C466FF50B2215FC,
        GROUP_NAME,
        "count_rust_https_files_pythonhosted_org_9c466ff50b2215fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c466ff50b2215fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c466ff50b2215fc)]
    fn rust_9c466ff50b2215fc(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c466ff50b2215fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c466ff50b2215fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C466FF50B2215FC,
        GROUP_NAME,
        "count_rust_https_files_pythonhosted_org_9c466ff50b2215fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c466ff50b2215fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c466ff50b2215fc)]
    fn reference_9c466ff50b2215fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c466ff50b2215fc"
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
                criterion::BenchmarkId::new(RUST_EAA9955B0CC4EC69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaa9955b0cc4ec69(regime);
                    bencher.iter(|| rust_eaa9955b0cc4ec69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAA9955B0CC4EC69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaa9955b0cc4ec69(regime);
                    bencher.iter(|| reference_eaa9955b0cc4ec69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A5245796DDDC795.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a5245796dddc795(regime);
                    bencher.iter(|| rust_6a5245796dddc795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A5245796DDDC795.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a5245796dddc795(regime);
                    bencher.iter(|| reference_6a5245796dddc795(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CE89A8EE940E7FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ce89a8ee940e7fa(regime);
                    bencher.iter(|| native_3ce89a8ee940e7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CE89A8EE940E7FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ce89a8ee940e7fa(regime);
                    bencher.iter(|| rust_3ce89a8ee940e7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CE89A8EE940E7FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ce89a8ee940e7fa(regime);
                    bencher.iter(|| reference_3ce89a8ee940e7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_526EEC510059DDCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_526eec510059ddcc(regime);
                    bencher.iter(|| native_526eec510059ddcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_526EEC510059DDCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_526eec510059ddcc(regime);
                    bencher.iter(|| rust_526eec510059ddcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_526EEC510059DDCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_526eec510059ddcc(regime);
                    bencher.iter(|| reference_526eec510059ddcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7E7983F07C1E107.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7e7983f07c1e107(regime);
                    bencher.iter(|| native_d7e7983f07c1e107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7E7983F07C1E107.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7e7983f07c1e107(regime);
                    bencher.iter(|| rust_d7e7983f07c1e107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7E7983F07C1E107.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7e7983f07c1e107(regime);
                    bencher.iter(|| reference_d7e7983f07c1e107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9B0A016DC1424F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9b0a016dc1424f3(regime);
                    bencher.iter(|| native_e9b0a016dc1424f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9B0A016DC1424F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9b0a016dc1424f3(regime);
                    bencher.iter(|| rust_e9b0a016dc1424f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9B0A016DC1424F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9b0a016dc1424f3(regime);
                    bencher.iter(|| reference_e9b0a016dc1424f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1DF4B8178A2C672.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1df4b8178a2c672(regime);
                    bencher.iter(|| rust_a1df4b8178a2c672(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1DF4B8178A2C672.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1df4b8178a2c672(regime);
                    bencher.iter(|| reference_a1df4b8178a2c672(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DC333928F07071C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4dc333928f07071c(regime);
                    bencher.iter(|| native_4dc333928f07071c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DC333928F07071C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dc333928f07071c(regime);
                    bencher.iter(|| rust_4dc333928f07071c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DC333928F07071C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dc333928f07071c(regime);
                    bencher.iter(|| reference_4dc333928f07071c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82B2BFC81CCA346C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82b2bfc81cca346c(regime);
                    bencher.iter(|| rust_82b2bfc81cca346c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82B2BFC81CCA346C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82b2bfc81cca346c(regime);
                    bencher.iter(|| reference_82b2bfc81cca346c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6666E5548A4E6EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6666e5548a4e6eb(regime);
                    bencher.iter(|| native_e6666e5548a4e6eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6666E5548A4E6EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6666e5548a4e6eb(regime);
                    bencher.iter(|| rust_e6666e5548a4e6eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6666E5548A4E6EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6666e5548a4e6eb(regime);
                    bencher.iter(|| reference_e6666e5548a4e6eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BC116A9D7A103C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bc116a9d7a103c6(regime);
                    bencher.iter(|| rust_3bc116a9d7a103c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BC116A9D7A103C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bc116a9d7a103c6(regime);
                    bencher.iter(|| reference_3bc116a9d7a103c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A7F11DC1581B362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a7f11dc1581b362(regime);
                    bencher.iter(|| native_1a7f11dc1581b362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A7F11DC1581B362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a7f11dc1581b362(regime);
                    bencher.iter(|| rust_1a7f11dc1581b362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A7F11DC1581B362.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a7f11dc1581b362(regime);
                    bencher.iter(|| reference_1a7f11dc1581b362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36E32FB156A4C8B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36e32fb156a4c8b2(regime);
                    bencher.iter(|| rust_36e32fb156a4c8b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36E32FB156A4C8B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36e32fb156a4c8b2(regime);
                    bencher.iter(|| reference_36e32fb156a4c8b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8D2904CF28C883A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8d2904cf28c883a(regime);
                    bencher.iter(|| rust_a8d2904cf28c883a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8D2904CF28C883A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8d2904cf28c883a(regime);
                    bencher.iter(|| reference_a8d2904cf28c883a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D87B4CE80D8359FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d87b4ce80d8359ff(regime);
                    bencher.iter(|| rust_d87b4ce80d8359ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D87B4CE80D8359FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d87b4ce80d8359ff(regime);
                    bencher.iter(|| reference_d87b4ce80d8359ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6421308B38F1D8C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6421308b38f1d8c9(regime);
                    bencher.iter(|| native_6421308b38f1d8c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6421308B38F1D8C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6421308b38f1d8c9(regime);
                    bencher.iter(|| rust_6421308b38f1d8c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6421308B38F1D8C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6421308b38f1d8c9(regime);
                    bencher.iter(|| reference_6421308b38f1d8c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15875326399880E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15875326399880e7(regime);
                    bencher.iter(|| native_15875326399880e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15875326399880E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15875326399880e7(regime);
                    bencher.iter(|| rust_15875326399880e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15875326399880E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15875326399880e7(regime);
                    bencher.iter(|| reference_15875326399880e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3B6FE4B5EF7B78F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3b6fe4b5ef7b78f(regime);
                    bencher.iter(|| native_c3b6fe4b5ef7b78f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3B6FE4B5EF7B78F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3b6fe4b5ef7b78f(regime);
                    bencher.iter(|| rust_c3b6fe4b5ef7b78f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3B6FE4B5EF7B78F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3b6fe4b5ef7b78f(regime);
                    bencher.iter(|| reference_c3b6fe4b5ef7b78f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D95D690102511C94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d95d690102511c94(regime);
                    bencher.iter(|| native_d95d690102511c94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D95D690102511C94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d95d690102511c94(regime);
                    bencher.iter(|| rust_d95d690102511c94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D95D690102511C94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d95d690102511c94(regime);
                    bencher.iter(|| reference_d95d690102511c94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1204EF431C1FDFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1204ef431c1fdfd(regime);
                    bencher.iter(|| rust_a1204ef431c1fdfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1204EF431C1FDFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1204ef431c1fdfd(regime);
                    bencher.iter(|| reference_a1204ef431c1fdfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6AFE6053A64F836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6afe6053a64f836(regime);
                    bencher.iter(|| rust_d6afe6053a64f836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6AFE6053A64F836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6afe6053a64f836(regime);
                    bencher.iter(|| reference_d6afe6053a64f836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F149B9107EDEFD9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f149b9107edefd9a(regime);
                    bencher.iter(|| rust_f149b9107edefd9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F149B9107EDEFD9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f149b9107edefd9a(regime);
                    bencher.iter(|| reference_f149b9107edefd9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A26A457372F98FBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a26a457372f98fbd(regime);
                    bencher.iter(|| rust_a26a457372f98fbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A26A457372F98FBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a26a457372f98fbd(regime);
                    bencher.iter(|| reference_a26a457372f98fbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AADC3901B380E1D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aadc3901b380e1d4(regime);
                    bencher.iter(|| rust_aadc3901b380e1d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AADC3901B380E1D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aadc3901b380e1d4(regime);
                    bencher.iter(|| reference_aadc3901b380e1d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D21B43315C3622C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d21b43315c3622c7(regime);
                    bencher.iter(|| rust_d21b43315c3622c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D21B43315C3622C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d21b43315c3622c7(regime);
                    bencher.iter(|| reference_d21b43315c3622c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16C72DEE7A4B18F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16c72dee7a4b18f2(regime);
                    bencher.iter(|| rust_16c72dee7a4b18f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16C72DEE7A4B18F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16c72dee7a4b18f2(regime);
                    bencher.iter(|| reference_16c72dee7a4b18f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03F6FA1703D075FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03f6fa1703d075ff(regime);
                    bencher.iter(|| rust_03f6fa1703d075ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F6FA1703D075FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f6fa1703d075ff(regime);
                    bencher.iter(|| reference_03f6fa1703d075ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3392F69CB4A1E41A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3392f69cb4a1e41a(regime);
                    bencher.iter(|| rust_3392f69cb4a1e41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3392F69CB4A1E41A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3392f69cb4a1e41a(regime);
                    bencher.iter(|| reference_3392f69cb4a1e41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68AF038E2E1CE710.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68af038e2e1ce710(regime);
                    bencher.iter(|| rust_68af038e2e1ce710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68AF038E2E1CE710.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68af038e2e1ce710(regime);
                    bencher.iter(|| reference_68af038e2e1ce710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EA0D2DFE57447F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ea0d2dfe57447f6(regime);
                    bencher.iter(|| rust_6ea0d2dfe57447f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EA0D2DFE57447F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ea0d2dfe57447f6(regime);
                    bencher.iter(|| reference_6ea0d2dfe57447f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_889F53FCE9DCB4B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_889f53fce9dcb4b5(regime);
                    bencher.iter(|| rust_889f53fce9dcb4b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_889F53FCE9DCB4B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_889f53fce9dcb4b5(regime);
                    bencher.iter(|| reference_889f53fce9dcb4b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C466FF50B2215FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c466ff50b2215fc(regime);
                    bencher.iter(|| rust_9c466ff50b2215fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C466FF50B2215FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c466ff50b2215fc(regime);
                    bencher.iter(|| reference_9c466ff50b2215fc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_EAA9955B0CC4EC69 , REFERENCE_EAA9955B0CC4EC69 , RUST_6A5245796DDDC795 , REFERENCE_6A5245796DDDC795 , NATIVE_3CE89A8EE940E7FA , RUST_3CE89A8EE940E7FA , REFERENCE_3CE89A8EE940E7FA , NATIVE_526EEC510059DDCC , RUST_526EEC510059DDCC , REFERENCE_526EEC510059DDCC , NATIVE_D7E7983F07C1E107 , RUST_D7E7983F07C1E107 , REFERENCE_D7E7983F07C1E107 , NATIVE_E9B0A016DC1424F3 , RUST_E9B0A016DC1424F3 , REFERENCE_E9B0A016DC1424F3 , RUST_A1DF4B8178A2C672 , REFERENCE_A1DF4B8178A2C672 , NATIVE_4DC333928F07071C , RUST_4DC333928F07071C , REFERENCE_4DC333928F07071C , RUST_82B2BFC81CCA346C , REFERENCE_82B2BFC81CCA346C , NATIVE_E6666E5548A4E6EB , RUST_E6666E5548A4E6EB , REFERENCE_E6666E5548A4E6EB , RUST_3BC116A9D7A103C6 , REFERENCE_3BC116A9D7A103C6 , NATIVE_1A7F11DC1581B362 , RUST_1A7F11DC1581B362 , REFERENCE_1A7F11DC1581B362 , RUST_36E32FB156A4C8B2 , REFERENCE_36E32FB156A4C8B2 , RUST_A8D2904CF28C883A , REFERENCE_A8D2904CF28C883A , RUST_D87B4CE80D8359FF , REFERENCE_D87B4CE80D8359FF , NATIVE_6421308B38F1D8C9 , RUST_6421308B38F1D8C9 , REFERENCE_6421308B38F1D8C9 , NATIVE_15875326399880E7 , RUST_15875326399880E7 , REFERENCE_15875326399880E7 , NATIVE_C3B6FE4B5EF7B78F , RUST_C3B6FE4B5EF7B78F , REFERENCE_C3B6FE4B5EF7B78F , NATIVE_D95D690102511C94 , RUST_D95D690102511C94 , REFERENCE_D95D690102511C94 , RUST_A1204EF431C1FDFD , REFERENCE_A1204EF431C1FDFD , RUST_D6AFE6053A64F836 , REFERENCE_D6AFE6053A64F836 , RUST_F149B9107EDEFD9A , REFERENCE_F149B9107EDEFD9A , RUST_A26A457372F98FBD , REFERENCE_A26A457372F98FBD , RUST_AADC3901B380E1D4 , REFERENCE_AADC3901B380E1D4 , RUST_D21B43315C3622C7 , REFERENCE_D21B43315C3622C7 , RUST_16C72DEE7A4B18F2 , REFERENCE_16C72DEE7A4B18F2 , RUST_03F6FA1703D075FF , REFERENCE_03F6FA1703D075FF , RUST_3392F69CB4A1E41A , REFERENCE_3392F69CB4A1E41A , RUST_68AF038E2E1CE710 , REFERENCE_68AF038E2E1CE710 , RUST_6EA0D2DFE57447F6 , REFERENCE_6EA0D2DFE57447F6 , RUST_889F53FCE9DCB4B5 , REFERENCE_889F53FCE9DCB4B5 , RUST_9C466FF50B2215FC , REFERENCE_9C466FF50B2215FC] , } , } ,);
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
